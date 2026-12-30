//! Skia on Vulkan: the udev renderer of a `vulkan` build.
//!
//! [`SkiaVkRenderer`] implements the Smithay renderer traits the GL
//! [`SkiaRenderer`](crate::skia_renderer::SkiaRenderer) implements, on a
//! Smithay Vulkan [`Device`] with a Skia Ganesh Vulkan context on its
//! graphics queue:
//!
//! - client dmabufs import as `VkImage`s with their explicit DRM format
//!   modifier and are sampled from the foreign queue family;
//! - shared-memory buffers and `import_memory` upload into Skia textures;
//! - dmabufs bind as wrapped render targets and are handed back to the
//!   foreign queue family in `GENERAL` layout after each frame;
//! - a frame's completion is a sync file from an empty submit after Skia's
//!   (see [`sync`]).
//!
//! winit and x11 stay on GL in every build.

// Rust guideline compliant 2026-02-21

mod context;
mod format;
mod frame;
mod retire;
mod sync;
mod texture;

#[cfg(test)]
mod tests;

pub use frame::SkiaVkFrame;
pub use sync::SkiaVkSync;
pub use texture::{SkiaVkMapping, SkiaVkTarget, SkiaVkTexture};

use std::{
    collections::{HashMap, HashSet},
    ffi::CStr,
    fmt,
    sync::{Arc, Mutex},
};

use layers::skia::{
    self,
    gpu::{self, backend_render_targets, backend_textures, surfaces, vk as skvk, DirectContext},
};
use smithay::{
    backend::{
        allocator::{
            dmabuf::{Dmabuf, WeakDmabuf},
            format::{get_opaque, FormatSet},
            Buffer as _, Format as DrmFormat, Fourcc,
        },
        renderer::{
            sync::SyncPoint, Bind, Blit, ContextId, DebugFlags, ExportMem, ImportDma, ImportDmaWl,
            ImportMem, ImportMemWl, Offscreen, Renderer, RendererSuper, TextureFilter,
        },
        vulkan::{
            device::{Device, DeviceError, QueueType},
            image::VulkanImage,
            PhysicalDevice,
        },
        SwapBuffersError,
    },
    reexports::{
        ash::{self, vk, vk::Handle},
        wayland_server::protocol::wl_buffer::WlBuffer,
    },
    utils::{Buffer, Physical, Rectangle, Size, Transform},
    wayland::{compositor::SurfaceData, shm},
};

use self::{
    format::{skia_format, ycbcr_conversion, SkiaFormat, FOURCCS},
    retire::{retire, Graveyard, RetireQueue, RetiredHandle},
    sync::{SyncFdSupport, SyncPool},
    texture::{TargetKind, TextureBacking, TextureMemory},
};
use crate::render_phase_stats::{FlushStep, FlushTimer};
use crate::renderer::{skia_surface::surface_props, SkiaSurface};

/// Skia's resource cache budget: room for exposé's scratch targets on a
/// large output, so they are reused from frame to frame (see `new`).
const RESOURCE_CACHE_BYTES: usize = 768 << 20;

/// How long a cached resource may go unused before Skia frees it.
const RESOURCE_IDLE_RELEASE: std::time::Duration = std::time::Duration::from_secs(10);

/// Device extensions the renderer needs, all of them passed on to Skia.
const DEVICE_EXTENSIONS: [&CStr; 6] = [
    ash::khr::external_memory_fd::NAME,
    ash::ext::external_memory_dma_buf::NAME,
    ash::ext::image_drm_format_modifier::NAME,
    ash::khr::external_semaphore_fd::NAME,
    ash::ext::queue_family_foreign::NAME,
    ash::khr::image_format_list::NAME,
];

/// Usage of a client dmabuf imported for sampling.
const TEXTURE_USAGE: vk::ImageUsageFlags = vk::ImageUsageFlags::from_raw(
    vk::ImageUsageFlags::SAMPLED.as_raw()
        | vk::ImageUsageFlags::TRANSFER_SRC.as_raw()
        | vk::ImageUsageFlags::TRANSFER_DST.as_raw(),
);

/// Usage of a client dmabuf of `fmt` imported for sampling.
///
/// YUV images are only sampled: drivers rarely allow transfers on them
/// with a DRM modifier, and Skia never copies from a texture it samples.
fn texture_usage(fmt: SkiaFormat) -> vk::ImageUsageFlags {
    if fmt.ycbcr {
        vk::ImageUsageFlags::SAMPLED
    } else {
        TEXTURE_USAGE
    }
}

/// Usage of a dmabuf bound as a render target.
const TARGET_USAGE: vk::ImageUsageFlags = vk::ImageUsageFlags::from_raw(
    vk::ImageUsageFlags::COLOR_ATTACHMENT.as_raw()
        | vk::ImageUsageFlags::SAMPLED.as_raw()
        | vk::ImageUsageFlags::TRANSFER_SRC.as_raw()
        | vk::ImageUsageFlags::TRANSFER_DST.as_raw(),
);

/// Errors of the Vulkan renderer.
#[derive(Debug, thiserror::Error)]
pub enum SkiaVkError {
    /// The physical device lacks a required extension.
    #[error("the Vulkan device lacks {0}")]
    MissingExtension(&'static str),
    /// Creating the logical device failed.
    #[error("creating the Vulkan device failed: {0}")]
    Device(#[from] DeviceError),
    /// `libvulkan` could not be loaded.
    #[error("loading libvulkan failed: {0}")]
    Loader(String),
    /// Skia refused to create a context on the device.
    #[error("Skia could not create a Vulkan context")]
    ContextCreation,
    /// A Vulkan call failed.
    #[error("Vulkan call failed: {0}")]
    Vk(#[from] vk::Result),
    /// Creating or importing a `VkImage` failed.
    #[error("Vulkan image: {0}")]
    Image(#[from] smithay::backend::vulkan::image::Error),
    /// The pixel format has no Skia mapping.
    #[error("unsupported pixel format {0:?}")]
    UnsupportedFormat(Fourcc),
    /// The dmabuf was refused as a render target before.
    #[error("the dmabuf cannot be rendered into")]
    RefusedTarget,
    /// Skia refused to wrap an image or render target.
    #[error("Skia could not wrap the image")]
    Wrap,
    /// Skia could not allocate a surface.
    #[error("Skia could not create a surface")]
    SurfaceCreation,
    /// A memory buffer is smaller than its size and format imply.
    #[error("buffer holds {got} bytes, {expected} expected")]
    BufferSize {
        /// Bytes the buffer should hold.
        expected: usize,
        /// Bytes it holds.
        got: usize,
    },
    /// A shared-memory buffer could not be accessed.
    #[error("shm buffer access failed: {0}")]
    Shm(#[from] shm::BufferAccessError),
    /// Reading pixels back failed.
    #[error("reading pixels back failed")]
    Readback,
    /// Nothing has been rendered or bound yet.
    #[error("no render target is bound")]
    NoTarget,
    /// The texture does not support the operation.
    #[error("the operation is not supported for this texture")]
    Unsupported,
    /// Waiting for a sync point was interrupted.
    #[error("waiting for a sync point was interrupted")]
    SyncInterrupted,
}

impl From<SkiaVkError> for SwapBuffersError {
    fn from(err: SkiaVkError) -> Self {
        match err {
            SkiaVkError::MissingExtension(_)
            | SkiaVkError::Device(_)
            | SkiaVkError::Loader(_)
            | SkiaVkError::ContextCreation
            | SkiaVkError::Vk(vk::Result::ERROR_DEVICE_LOST) => {
                SwapBuffersError::ContextLost(Box::new(err))
            }
            err => SwapBuffersError::TemporaryFailure(Box::new(err)),
        }
    }
}

type PlaneImageQueue = Arc<Mutex<Vec<VulkanImage>>>;

/// Keeps a plane slot's `VkImage` alive while its Skia surface renders into it.
///
/// Dropping it queues the image; the next
/// [`SkiaVkRenderer::flush_planes_for_scanout`] retires it into the graveyard,
/// which destroys it once the GPU has completed the frame submitted then.
pub struct PlaneTextureRelease {
    image: Option<VulkanImage>,
    queue: PlaneImageQueue,
}

impl Drop for PlaneTextureRelease {
    fn drop(&mut self) {
        if let (Some(image), Ok(mut queue)) = (self.image.take(), self.queue.lock()) {
            queue.push(image);
        }
    }
}

/// Per-surface cache of the texture a shared-memory buffer uploads into.
#[derive(Default)]
struct ShmCache(Mutex<Option<(ContextId<SkiaVkTexture>, SkiaVkTexture)>>);

/// Skia Ganesh on a Smithay Vulkan device.
pub struct SkiaVkRenderer {
    /// The Skia context every surface and texture of this renderer lives in.
    ///
    /// Named like the GL renderer's field, which lay-rs is handed. Always
    /// `Some` until the renderer drops.
    pub context: Option<DirectContext>,
    device: Device,
    physical_device: PhysicalDevice,
    context_id: ContextId<SkiaVkTexture>,
    sync_fd: SyncFdSupport,
    sync_pool: SyncPool,
    texture_formats: FormatSet,
    render_formats: FormatSet,
    /// Client dmabufs imported for sampling, keyed weakly so the cache never
    /// keeps a dropped buffer alive.
    dmabuf_cache: HashMap<WeakDmabuf, VulkanImage>,
    /// Live textures of client dmabufs, handed back to the foreign queue
    /// family after every submit (see [`Self::release_sampled`]) and fenced
    /// for reading by it (see [`Self::fence_sampled_reads`]).
    sampled: Vec<(std::sync::Weak<TextureBacking>, gpu::BackendTexture, Dmabuf)>,
    /// Dmabufs wrapped as render targets.
    target_cache: HashMap<WeakDmabuf, SkiaVkTarget>,
    /// Subpixel layout the dmabufs bound from now on are scanned out with,
    /// set by the backend around an output's frame (see
    /// [`crate::renderer::active::SkiaDeviceRenderer::set_target_pixel_geometry`]).
    target_pixel_geometry: skia::PixelGeometry,
    /// Dmabufs the device cannot render into, so they are not retried every frame.
    refused_targets: HashSet<WeakDmabuf>,
    /// The target last bound or rendered to; the screenshare blit reads it.
    current_target: Option<SkiaVkTarget>,
    plane_releases: PlaneImageQueue,
    /// Plane dmabufs rendered into this frame; `flush_planes_for_scanout`
    /// attaches the frame's fence to them (see [`Self::note_scanout_write`]).
    scanout_writes: Vec<Dmabuf>,
    /// The kernel refused a write fence once, so every plane flush waits on
    /// the CPU instead of retrying the ioctl per frame.
    scanout_fences_unsupported: bool,
    /// Set once attaching a read fence to a client dmabuf failed: from then
    /// on every frame waits for the GPU on the CPU before the buffers it
    /// sampled can go back to their clients.
    read_fences_unsupported: bool,
    /// Memory of dropped textures and targets, destroyed once the GPU is done with it.
    graveyard: Graveyard,
    upscale_filter: TextureFilter,
    downscale_filter: TextureFilter,
    debug_flags: DebugFlags,
}

impl fmt::Debug for SkiaVkRenderer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SkiaVkRenderer")
            .field("device", &self.physical_device.name())
            .field("sync_fd", &self.sync_fd)
            .finish_non_exhaustive()
    }
}

impl SkiaVkRenderer {
    /// Creates the renderer on `phd`'s graphics queue.
    ///
    /// # Errors
    ///
    /// Fails when the device lacks one of the dmabuf, modifier or sync-file
    /// extensions, when the logical device cannot be created, or when Skia
    /// refuses the device.
    pub fn new(phd: &PhysicalDevice) -> Result<Self, SkiaVkError> {
        for ext in DEVICE_EXTENSIONS {
            if !phd.has_device_extension(ext) {
                return Err(SkiaVkError::MissingExtension(
                    ext.to_str().unwrap_or("a device extension"),
                ));
            }
        }

        // YUV video buffers are sampled through a YCbCr conversion; without
        // the feature they are not offered.
        let ycbcr = context::supports_ycbcr(phd);
        let mut vk11 =
            vk::PhysicalDeviceVulkan11Features::default().sampler_ycbcr_conversion(ycbcr);
        let mut features = vk::PhysicalDeviceFeatures2::default().push_next(&mut vk11);
        let device = Device::new(
            phd,
            &DEVICE_EXTENSIONS,
            &mut features,
            QueueType::Graphics,
            false,
        )?;
        let mut context = context::create(phd, &device, &DEVICE_EXTENSIONS, &features)?;
        // Skia's default budget (256 MiB) is less than an animated exposé
        // keeps in flight on one 2880×1920 output (about 420 MiB with six
        // windows): over it, the cache frees its full-screen scratch targets
        // after every frame and allocates them again on the next — three
        // 32 MiB GEM objects a frame, ~12 ms of CPU, and the animation at
        // half rate. Unused resources are handed back in `submit_target`.
        context.set_resource_cache_limit(RESOURCE_CACHE_BYTES);

        // The device lists alpha formats only; an `X` fourcc shares its
        // Vulkan format with its alpha twin, so it is offered alongside.
        // Without them a client with no alpha channel, XWayland's depth-24
        // windows among others, has no format to allocate.
        let formats_for = |usage: vk::ImageUsageFlags| -> FormatSet {
            device
                .formats()
                .map(|entry| entry.format)
                .filter(|format| {
                    let Some(fmt) = skia_format(format.code) else {
                        return false;
                    };
                    // YUV is sample-only, and only with the YCbCr feature.
                    if fmt.ycbcr && (!ycbcr || usage != TEXTURE_USAGE) {
                        return false;
                    }
                    let usage = if fmt.ycbcr { texture_usage(fmt) } else { usage };
                    matches!(phd.drm_format_info(*format, usage), Ok(Some(_)))
                })
                .flat_map(|format| {
                    let opaque = get_opaque(format.code).map(|code| DrmFormat {
                        code,
                        modifier: format.modifier,
                    });
                    std::iter::once(format).chain(opaque)
                })
                .filter(|format| skia_format(format.code).is_some())
                .collect()
        };
        let texture_formats = formats_for(TEXTURE_USAGE);
        let render_formats = formats_for(TARGET_USAGE);
        let sync_fd = sync::sync_fd_support(phd);

        tracing::info!(
            "Rendering with Skia on Vulkan: {} ({}), render node {:?}, Vulkan {}, \
             {} texture and {} render formats, sync files: export {} import {}",
            phd.name(),
            phd.driver()
                .map(|d| d.name.as_str())
                .unwrap_or("unknown driver"),
            device.node().and_then(|node| node.dev_path()),
            phd.api_version(),
            texture_formats.iter().count(),
            render_formats.iter().count(),
            sync_fd.export,
            sync_fd.import,
        );

        Ok(Self {
            context: Some(context),
            device,
            physical_device: phd.clone(),
            context_id: ContextId::new(),
            sync_fd,
            sync_pool: SyncPool::default(),
            texture_formats,
            render_formats,
            dmabuf_cache: HashMap::new(),
            sampled: Vec::new(),
            target_cache: HashMap::new(),
            target_pixel_geometry: skia::PixelGeometry::Unknown,
            refused_targets: HashSet::new(),
            current_target: None,
            plane_releases: PlaneImageQueue::default(),
            scanout_writes: Vec::new(),
            scanout_fences_unsupported: false,
            read_fences_unsupported: false,
            graveyard: Graveyard::default(),
            upscale_filter: TextureFilter::Linear,
            downscale_filter: TextureFilter::Linear,
            debug_flags: DebugFlags::empty(),
        })
    }

    /// The Skia context.
    fn ctx(&mut self) -> &mut DirectContext {
        self.context
            .as_mut()
            .expect("the Skia context lives as long as the renderer")
    }

    /// Formats a dmabuf can have to be bound as a render target.
    pub fn dmabuf_render_formats(&self) -> FormatSet {
        self.render_formats.clone()
    }

    /// The surface of the target last bound or rendered to.
    pub fn current_skia_renderer(&mut self) -> Option<&SkiaSurface> {
        self.current_target
            .as_ref()
            .map(|target| &target.skia_surface)
    }

    /// The target last rendered to, read back into memory, with the subpixel
    /// layout it was drawn for. Like [`ExportMem::copy_framebuffer`] it hands
    /// a dmabuf target back to the foreign queue family afterwards, so the
    /// buffer still scans out.
    pub fn read_current_frame(&mut self) -> Option<(skia::Image, skia::PixelGeometry)> {
        let target = self.current_target.clone()?;
        let geometry = target.skia_surface.pixel_geometry();
        let mut surface = target.skia_surface.surface.clone();
        let info = skia::ImageInfo::new_n32_premul((surface.width(), surface.height()), None);
        let row_bytes = info.min_row_bytes();
        let mut data = vec![0u8; row_bytes * surface.height().max(0) as usize];
        let read = surface.read_pixels(&info, &mut data, row_bytes, (0, 0));
        self.flush_target(&target);
        self.ctx().submit(None);
        if !read {
            return None;
        }
        let image = skia::images::raster_from_data(&info, skia::Data::new_copy(&data), row_bytes)?;
        Some((image, geometry))
    }

    /// Waits for `sync` on the GPU if it can be imported, on the CPU otherwise.
    pub(crate) fn wait_sync(&mut self, sync: &SyncPoint) -> Result<(), SkiaVkError> {
        if sync.is_reached() {
            return Ok(());
        }
        if self.sync_fd.import {
            if let Some(fd) = sync.export() {
                match self.sync_pool.wait(&self.device, fd) {
                    Ok(()) => return Ok(()),
                    Err(err) => tracing::debug!(?err, "GPU wait failed, waiting on the CPU"),
                }
            }
        }
        sync.wait().map_err(|_| SkiaVkError::SyncInterrupted)
    }

    /// Submits everything drawn into `target` and returns when it will be done.
    ///
    /// A dmabuf target is released to the foreign queue family in `GENERAL`
    /// layout, so KMS or another device can read it, and so Skia acquires it
    /// again on the next frame.
    pub(crate) fn submit_target(
        &mut self,
        target: &SkiaVkTarget,
    ) -> Result<SyncPoint, SkiaVkError> {
        let mut timer = FlushTimer::start();
        self.flush_target(target);
        self.ctx().flush(None);
        timer.finish_step(FlushStep::Draws);
        self.release_sampled();
        self.ctx().submit(None);
        timer.finish_step(FlushStep::Submit);
        let sync = match self.sync_pool.signal(&self.device, self.sync_fd)? {
            Some(sync) => {
                if !self.fence_sampled_reads(sync.fd()) {
                    let _ = smithay::backend::renderer::sync::Fence::wait(&sync);
                }
                SyncPoint::from(sync)
            }
            // No `SYNC_FD` export: `signal` already waited for the queue.
            None => SyncPoint::signaled(),
        };
        self.reap();
        // The larger budget is a ceiling, not a reservation: what no frame
        // has used for a while (an exposé closed, a window gone) goes back.
        self.ctx()
            .perform_deferred_cleanup(RESOURCE_IDLE_RELEASE, None);
        timer.finish_step(FlushStep::Sync);
        self.debug_gpu_memory();
        Ok(sync)
    }

    /// The Vulkan twin of the GL renderer's report: `touch /tmp/otto-gpumem`
    /// logs Skia's resource cache and lay-rs' node surfaces once a second,
    /// and `echo <MiB> > /tmp/otto-skia-cache-mb` sets the cache budget, for
    /// telling a cache that churns (frees and reallocates its scratch
    /// targets every frame) from one that is merely big.
    fn debug_gpu_memory(&mut self) {
        if !crate::debug_hooks::ENABLED {
            return;
        }
        if let Some(text) = crate::debug_hooks::take_file("/tmp/otto-skia-cache-mb") {
            if let Ok(mib) = text.trim().parse::<usize>() {
                self.ctx().set_resource_cache_limit(mib << 20);
                tracing::info!(target: "otto::gpumem", "skia cache limit set to {mib} MiB");
            }
        }
        if !crate::debug_hooks::toggle("/tmp/otto-gpumem") {
            return;
        }
        thread_local! {
            static LAST: std::cell::Cell<Option<std::time::Instant>> = const { std::cell::Cell::new(None) };
        }
        let due = LAST.with(|last| {
            let due = last
                .get()
                .is_none_or(|t| t.elapsed() >= std::time::Duration::from_secs(1));
            if due {
                last.set(Some(std::time::Instant::now()));
            }
            due
        });
        if !due {
            return;
        }
        let ctx = self.ctx();
        let usage = ctx.resource_cache_usage();
        let purgeable = ctx.resource_cache_purgeable_bytes();
        let limit = ctx.resource_cache_limit();
        let (node_surfaces, node_surface_bytes) = layers::drawing::node_surfaces_stats();
        tracing::info!(
            target: "otto::gpumem",
            "skia cache: {} resources, {} MiB used, {} MiB purgeable, {} MiB limit; \
             lay-rs node surfaces: {node_surfaces}, {} MiB; client imports: {}",
            usage.resource_count,
            usage.resource_bytes >> 20,
            purgeable >> 20,
            limit >> 20,
            node_surface_bytes >> 20,
            self.dmabuf_cache.len(),
        );
    }

    /// Flushes what was drawn into, or read from, `target`.
    ///
    /// A dmabuf target is released to the foreign queue family in `GENERAL`
    /// layout, where KMS and other devices expect it, whatever Skia last
    /// used it for.
    fn flush_target(&mut self, target: &SkiaVkTarget) {
        let mut surface = target.skia_surface.surface.clone();
        let ctx = self.ctx();
        if target.is_dmabuf() {
            let state = skvk::mutable_texture_states::new_vulkan(
                skvk::ImageLayout::GENERAL,
                vk::QUEUE_FAMILY_FOREIGN_EXT,
            );
            ctx.flush_surface_with_texture_state(
                &mut surface,
                &gpu::FlushInfo::default(),
                Some(&state),
            );
        } else {
            ctx.flush_surface(&mut surface);
        }
    }

    /// Hands every sampled client dmabuf back to the foreign queue family.
    ///
    /// Skia acquires a foreign image from `QUEUE_FAMILY_FOREIGN_EXT` when it
    /// first samples it; the matching release is recorded here, after the
    /// frame's draws are flushed and before they are submitted, so the client
    /// and KMS see the buffer owned by no queue again. Skia skips images
    /// already in that state, so textures not drawn this frame cost nothing.
    fn release_sampled(&mut self) {
        let state = skvk::mutable_texture_states::new_vulkan(
            skvk::ImageLayout::GENERAL,
            vk::QUEUE_FAMILY_FOREIGN_EXT,
        );
        let mut sampled = std::mem::take(&mut self.sampled);
        sampled.retain(|(backing, _, _)| backing.strong_count() > 0);
        let ctx = self.ctx();
        for (_, backend, _) in &sampled {
            ctx.set_backend_texture_state(backend, &state);
        }
        self.sampled = sampled;
    }

    /// Destroys retired memory the GPU is done with.
    fn reap(&mut self) {
        self.sync_pool.reclaim(&self.device);
        self.graveyard
            .reap(self.sync_pool.submitted(), self.sync_pool.completed());
    }

    /// Retires the render targets of dmabufs that no longer exist.
    fn evict_dead_targets(&mut self) {
        let queue = self.graveyard.queue();
        self.target_cache.retain(|weak, target| {
            if !weak.is_gone() {
                return true;
            }
            retire_target(&queue, target);
            false
        });
    }

    /// Sets the subpixel layout of the dmabufs bound from now on.
    pub fn set_target_pixel_geometry(&mut self, pixel_geometry: skia::PixelGeometry) {
        self.target_pixel_geometry = pixel_geometry;
    }

    /// Records that `dmabuf` was rendered into for scanout this frame.
    ///
    /// [`Self::flush_planes_for_scanout`] attaches the frame's fence to it,
    /// so the KMS commit waits for the writes instead of the CPU.
    pub fn note_scanout_write(&mut self, dmabuf: &Dmabuf) {
        self.scanout_writes.push(dmabuf.clone());
    }

    /// Submits every plane surface rendered this frame, makes the KMS commit
    /// wait for those writes, and retires the images of plane slots dropped
    /// since the last call.
    ///
    /// The frame's sync file goes onto each written dmabuf as a write fence,
    /// which the atomic commit honours through implicit sync, so the thread
    /// is back in the event loop while the GPU draws. The CPU blocks only
    /// when a sync file cannot be made or attached (no `SYNC_FD` export, a
    /// kernel before 6.0).
    ///
    /// Call once per frame, after the last plane render and before handing
    /// the buffers to the DRM compositor.
    pub fn flush_planes_for_scanout(&mut self) {
        self.ctx().flush(None);
        self.release_sampled();
        self.ctx().submit(None);
        let writes = std::mem::take(&mut self.scanout_writes);
        self.sync_scanout_writes(&writes);
        self.retire_plane_textures();
        self.reap();
    }

    /// Fences `writes` with everything submitted so far, waiting on the CPU
    /// when the fence cannot reach the buffers.
    ///
    /// Always signals a frame serial, even without writes: the graveyard
    /// dates retired memory by it (see [`Self::reap`]). Without writes there
    /// is nothing for KMS to wait for, so nothing waits.
    fn sync_scanout_writes(&mut self, writes: &[Dmabuf]) {
        let fence_wanted = !writes.is_empty() && !self.scanout_fences_unsupported;
        let sync = match self.sync_pool.signal(&self.device, self.sync_fd) {
            // No `SYNC_FD` export: `signal` already waited for the queue.
            Ok(None) => return,
            Ok(Some(sync)) => sync,
            Err(err) => {
                tracing::warn!(
                    ?err,
                    "signalling the plane flush failed, waiting for the queue"
                );
                // SAFETY: the queue belongs to `device` and is only used from this thread.
                if let Err(err) = unsafe { self.device.vk().queue_wait_idle(*self.device.queue()) }
                {
                    tracing::warn!(?err, "waiting for the Vulkan queue failed");
                }
                return;
            }
        };
        // The client buffers this frame sampled must not be drawn into again
        // before the GPU is done reading them; the CPU used to wait for the
        // whole queue here, which made sure of it.
        let reads_fenced = self.fence_sampled_reads(sync.fd());
        if fence_wanted {
            let attached = writes
                .iter()
                .all(|dmabuf| sync::attach_write_fence(dmabuf, sync.fd()).is_ok());
            if attached && reads_fenced {
                return;
            }
            if attached {
                if smithay::backend::renderer::sync::Fence::wait(&sync).is_err() {
                    tracing::warn!("waiting for the plane flush was interrupted");
                }
                return;
            }
            self.scanout_fences_unsupported = true;
            tracing::warn!(
                "cannot attach write fences to plane buffers; plane flushes wait on the CPU"
            );
        } else if writes.is_empty() && reads_fenced {
            return;
        }
        if smithay::backend::renderer::sync::Fence::wait(&sync).is_err() {
            tracing::warn!("waiting for the plane flush was interrupted");
        }
    }

    /// Makes every live client dmabuf wait, before its client draws into it
    /// again, for the GPU work `sync_file` stands for — the frame just
    /// submitted, which may have sampled it.
    ///
    /// Vulkan does not tell the kernel it is reading an imported buffer the
    /// way GL does, so without this a client given its buffer back (a fast
    /// one, like a browser) can repaint it while the GPU is still sampling
    /// it, and parts of the window show half of one frame and half of the
    /// next. Fencing a buffer the client still waits for costs nothing.
    ///
    /// Returns `false` when the fence cannot be attached (a kernel before
    /// 6.0): the caller then waits for the GPU on the CPU instead.
    fn fence_sampled_reads(&mut self, sync_file: std::os::fd::BorrowedFd<'_>) -> bool {
        if self.read_fences_unsupported {
            return false;
        }
        let attached = self
            .sampled
            .iter()
            .filter(|(backing, _, _)| backing.strong_count() > 0)
            .all(|(_, _, dmabuf)| sync::attach_read_fence(dmabuf, sync_file).is_ok());
        if !attached {
            self.read_fences_unsupported = true;
            tracing::warn!(
                "cannot attach read fences to client buffers; frames wait for the GPU on the CPU"
            );
        }
        attached
    }

    /// Hands the images of plane slots dropped since the last call to the
    /// graveyard, which destroys each once the GPU completes the frame
    /// submitted now — the last one that could have drawn into it.
    fn retire_plane_textures(&mut self) {
        let released = std::mem::take(
            &mut *self
                .plane_releases
                .lock()
                .unwrap_or_else(|e| e.into_inner()),
        );
        let queue = self.graveyard.queue();
        for image in released {
            retire(&queue, RetiredHandle::Released, Box::new(image));
        }
    }

    /// Destroys the images of plane slots dropped since the last call.
    ///
    /// Only for the renderer's drop, once the device is idle; a frame uses
    /// [`Self::retire_plane_textures`].
    fn release_plane_textures(&mut self) {
        let released = std::mem::take(
            &mut *self
                .plane_releases
                .lock()
                .unwrap_or_else(|e| e.into_inner()),
        );
        drop(released);
    }

    /// Wraps `dmabuf` as a Skia render target with `pixel_geometry`.
    fn wrap_dmabuf_target(
        &mut self,
        dmabuf: &Dmabuf,
        pixel_geometry: skia::PixelGeometry,
    ) -> Result<SkiaVkTarget, SkiaVkError> {
        let code = dmabuf.format().code;
        let fmt = skia_format(code).ok_or(SkiaVkError::UnsupportedFormat(code))?;
        let image = VulkanImage::new_from_dmabuf(&self.device, dmabuf, TARGET_USAGE)?;
        if image.format() != fmt.vk {
            return Err(SkiaVkError::UnsupportedFormat(code));
        }
        let size = dmabuf.size();
        // GENERAL, not UNDEFINED: a swapchain slot rendered with partial
        // damage keeps the content of its last frame.
        let info = image_info(&image, fmt, skvk::ImageLayout::GENERAL, None);
        let render_target = backend_render_targets::make_vk((size.w, size.h), &info);
        let ctx = self.ctx();
        let surface = surfaces::wrap_backend_render_target(
            ctx,
            &render_target,
            gpu::SurfaceOrigin::TopLeft,
            fmt.color_type,
            None,
            Some(&surface_props(pixel_geometry)),
        )
        .ok_or(SkiaVkError::Wrap)?;
        Ok(SkiaVkTarget {
            skia_surface: SkiaSurface {
                gr_context: ctx.clone(),
                surface,
            },
            format: code,
            kind: TargetKind::Dmabuf(image),
        })
    }

    /// Returns the cached render target of `dmabuf`, wrapping it on first use.
    ///
    /// With `pixel_geometry`, a target cached with another layout is wrapped
    /// again; with `None`, as a blit destination, any cached one will do.
    fn dmabuf_target(
        &mut self,
        dmabuf: &Dmabuf,
        pixel_geometry: Option<skia::PixelGeometry>,
    ) -> Result<SkiaVkTarget, SkiaVkError> {
        // Evict first: a new buffer can reuse a dead buffer's address, which
        // would otherwise alias its stale entry.
        self.evict_dead_targets();
        self.refused_targets.retain(|weak| !weak.is_gone());

        let key = dmabuf.weak();
        if let Some(target) = self.target_cache.get(&key) {
            let surface = &target.skia_surface;
            if pixel_geometry.is_none_or(|geometry| surface.pixel_geometry() == geometry) {
                return Ok(target.clone());
            }
            if let Some(stale) = self.target_cache.remove(&key) {
                retire_target(&self.graveyard.queue(), &stale);
            }
        }
        if self.refused_targets.contains(&key) {
            return Err(SkiaVkError::RefusedTarget);
        }
        let pixel_geometry = pixel_geometry.unwrap_or(skia::PixelGeometry::Unknown);
        match self.wrap_dmabuf_target(dmabuf, pixel_geometry) {
            Ok(target) => {
                self.target_cache.insert(key, target.clone());
                Ok(target)
            }
            Err(err) => {
                let format = dmabuf.format();
                tracing::warn!(
                    "cannot render into dmabuf {:?} ({:x?}): {err}",
                    format.code,
                    format.modifier
                );
                self.refused_targets.insert(key);
                Err(err)
            }
        }
    }

    /// Imports `dmabuf` for sampling.
    ///
    /// The `VkImage` is cached per buffer, but the Skia image is wrapped anew
    /// on every import: a re-import follows a client commit, after which the
    /// buffer is back in the foreign queue family and Skia must not trust the
    /// layout it last saw.
    fn import_dmabuf_texture(
        &mut self,
        dmabuf: &Dmabuf,
        damage: Option<&[Rectangle<i32, Buffer>]>,
    ) -> Result<SkiaVkTexture, SkiaVkError> {
        self.dmabuf_cache.retain(|weak, _| !weak.is_gone());
        let code = dmabuf.format().code;
        let fmt = skia_format(code).ok_or(SkiaVkError::UnsupportedFormat(code))?;
        let image = match self.dmabuf_cache.get(&dmabuf.weak()) {
            Some(image) => image.clone(),
            None => {
                let image = VulkanImage::new_from_dmabuf(&self.device, dmabuf, texture_usage(fmt))?;
                self.dmabuf_cache.insert(dmabuf.weak(), image.clone());
                image
            }
        };
        if image.format() != fmt.vk {
            return Err(SkiaVkError::UnsupportedFormat(code));
        }
        let size = dmabuf.size();
        let ycbcr = if fmt.ycbcr {
            let format = dmabuf.format();
            let features = self
                .device
                .formats()
                .find(|entry| entry.format == format)
                .map(|entry| {
                    entry
                        .modifier_properties
                        .drm_format_modifier_tiling_features
                })
                .ok_or(SkiaVkError::UnsupportedFormat(code))?;
            ycbcr_conversion(fmt, features, size.h)
        } else {
            None
        };
        let info = image_info(&image, fmt, skvk::ImageLayout::GENERAL, ycbcr);
        // SAFETY: the texture's backing keeps the image alive, and retires it
        // until the Skia image is unreachable and the GPU is done with it.
        let backend =
            unsafe { backend_textures::make_vk((size.w, size.h), &info, "client dmabuf") };
        let sk_image = skia::Image::from_texture(
            self.ctx(),
            &backend,
            gpu::SurfaceOrigin::TopLeft,
            fmt.color_type,
            fmt.alpha_type(),
            None,
        )
        .ok_or(SkiaVkError::Wrap)?;
        let backing = Arc::new(TextureBacking::new(
            TextureMemory::Dmabuf { _image: image },
            sk_image.clone(),
            false,
            self.graveyard.queue(),
        ));
        self.sampled
            .push((Arc::downgrade(&backing), backend, dmabuf.clone()));
        Ok(SkiaVkTexture {
            backing,
            image: sk_image,
            has_alpha: !fmt.opaque,
            padding_alpha: fmt.opaque,
            format: Some(code),
            damage: damage.map(|damage| damage.to_vec()),
        })
    }

    /// Uploads `data` (rows of `stride` bytes) into a new Skia texture.
    fn upload(
        &mut self,
        data: &[u8],
        stride: usize,
        format: Fourcc,
        size: Size<i32, Buffer>,
        flipped: bool,
    ) -> Result<SkiaVkTexture, SkiaVkError> {
        let fmt = skia_format(format).ok_or(SkiaVkError::UnsupportedFormat(format))?;
        let info = fmt.image_info(size.w, size.h);
        let ctx = self.ctx();
        let mut surface = surfaces::render_target(
            ctx,
            gpu::Budgeted::Yes,
            &info,
            None,
            gpu::SurfaceOrigin::TopLeft,
            None,
            false,
            None,
        )
        .ok_or(SkiaVkError::SurfaceCreation)?;
        write_rows(
            &mut surface,
            &info,
            data,
            stride,
            Rectangle::from_size(size),
            flipped,
        )?;
        let backend = surfaces::get_backend_texture(
            &mut surface,
            skia::surface::BackendHandleAccess::FlushRead,
        )
        .ok_or(SkiaVkError::Wrap)?;
        let image = skia::Image::from_texture(
            ctx,
            &backend,
            gpu::SurfaceOrigin::TopLeft,
            fmt.color_type,
            fmt.alpha_type(),
            None,
        )
        .ok_or(SkiaVkError::Wrap)?;
        ctx.flush_and_submit_surface(&mut surface, None);
        Ok(SkiaVkTexture {
            backing: Arc::new(TextureBacking::new(
                TextureMemory::Memory(surface),
                image.clone(),
                flipped,
                self.graveyard.queue(),
            )),
            image,
            has_alpha: !fmt.opaque,
            padding_alpha: fmt.opaque,
            format: Some(format),
            damage: None,
        })
    }

    /// Writes `region` of `data` (rows of `stride` bytes) into a memory texture.
    fn write_memory(
        &mut self,
        texture: &SkiaVkTexture,
        data: &[u8],
        stride: usize,
        region: Rectangle<i32, Buffer>,
    ) -> Result<(), SkiaVkError> {
        let mut memory = texture
            .backing
            .memory_surface()
            .ok_or(SkiaVkError::Unsupported)?;
        let Some(TextureMemory::Memory(surface)) = memory.as_mut() else {
            return Err(SkiaVkError::Unsupported);
        };
        let info = surface.image_info();
        write_rows(
            surface,
            &info,
            data,
            stride,
            region,
            texture.backing.flipped,
        )?;
        self.ctx().flush_and_submit_surface(surface, None);
        Ok(())
    }

    /// Draws `src` of `from` into `dst` of `to`, replacing what is there.
    fn copy_between(
        &mut self,
        from: &SkiaVkTarget,
        to: &SkiaVkTarget,
        src: Rectangle<i32, Physical>,
        dst: Rectangle<i32, Physical>,
        filter: TextureFilter,
    ) -> Result<(), SkiaVkError> {
        let mut from_surface = from.skia_surface.surface.clone();
        let bounds = skia::IRect::from_xywh(src.loc.x, src.loc.y, src.size.w, src.size.h);
        let full = skia::IRect::from_wh(from_surface.width(), from_surface.height());
        let bounds = skia::IRect::intersect(&bounds, &full).ok_or(SkiaVkError::Readback)?;
        let image = from_surface
            .image_snapshot_with_bounds(bounds)
            .ok_or(SkiaVkError::Readback)?;
        // The snapshot starts at the clipped origin; shift the destination
        // by as much as the source was clipped.
        let scale_x = dst.size.w as f32 / src.size.w.max(1) as f32;
        let scale_y = dst.size.h as f32 / src.size.h.max(1) as f32;
        let dst_rect = skia::Rect::from_xywh(
            dst.loc.x as f32 + (bounds.left - src.loc.x) as f32 * scale_x,
            dst.loc.y as f32 + (bounds.top - src.loc.y) as f32 * scale_y,
            bounds.width() as f32 * scale_x,
            bounds.height() as f32 * scale_y,
        );
        let sampling = match filter {
            TextureFilter::Nearest => {
                skia::SamplingOptions::new(skia::FilterMode::Nearest, skia::MipmapMode::None)
            }
            TextureFilter::Linear => {
                skia::SamplingOptions::new(skia::FilterMode::Linear, skia::MipmapMode::None)
            }
        };
        let mut paint = skia::Paint::default();
        paint.set_blend_mode(skia::BlendMode::Src);
        let mut to_surface = to.skia_surface.surface.clone();
        to_surface
            .canvas()
            .draw_image_rect_with_sampling_options(&image, None, dst_rect, sampling, &paint);
        // The snapshot read the source; hand a dmabuf source back.
        self.flush_target(from);
        Ok(())
    }

    /// Copies part of the current frame into `dst_dmabuf`.
    ///
    /// The copy is fenced into the dmabuf itself (an implicit write fence),
    /// so a consumer that reads it with implicit sync waits for the GPU; if
    /// the kernel cannot take the fence, this blocks until the copy is done.
    /// The current target stays what it was.
    ///
    /// # Errors
    ///
    /// Fails when nothing has been rendered yet or the dmabuf cannot be
    /// rendered into.
    pub fn blit_current_frame(
        &mut self,
        dst_dmabuf: &Dmabuf,
        src: Rectangle<i32, Physical>,
        dst: Rectangle<i32, Physical>,
    ) -> Result<(), SkiaVkError> {
        let source = self.current_target.clone().ok_or(SkiaVkError::NoTarget)?;
        let target = self.dmabuf_target(dst_dmabuf, None)?;
        self.copy_between(&source, &target, src, dst, TextureFilter::Linear)?;
        let sync = self.submit_target(&target)?;
        let attached = sync
            .get::<SkiaVkSync>()
            .map(|fence| sync::attach_write_fence(dst_dmabuf, fence.fd()));
        if let Some(Err(err)) = attached {
            tracing::debug!(?err, "cannot attach the blit fence to the dmabuf, waiting");
            sync.wait().map_err(|_| SkiaVkError::SyncInterrupted)?;
        }
        Ok(())
    }

    /// Wraps `dmabuf` as a render target for a plane slot.
    ///
    /// Returns the surface and a token that keeps the `VkImage` alive; drop
    /// the token after the surface.
    ///
    /// # Errors
    ///
    /// Fails when the format cannot be rendered into.
    pub fn create_surface_from_dmabuf(
        &mut self,
        dmabuf: &Dmabuf,
    ) -> Result<(SkiaSurface, PlaneTextureRelease), SkiaVkError> {
        let target = self.wrap_dmabuf_target(dmabuf, skia::PixelGeometry::Unknown)?;
        let TargetKind::Dmabuf(image) = target.kind else {
            return Err(SkiaVkError::Wrap);
        };
        Ok((
            target.skia_surface,
            PlaneTextureRelease {
                image: Some(image),
                queue: self.plane_releases.clone(),
            },
        ))
    }

    /// Imports a shared-memory buffer, reusing the surface's texture when
    /// its size and format still match.
    fn import_shm(
        &mut self,
        buffer: &WlBuffer,
        surface: Option<&SurfaceData>,
        damage: &[Rectangle<i32, Buffer>],
    ) -> Result<SkiaVkTexture, SkiaVkError> {
        let cache = surface.map(|surface| {
            surface
                .data_map
                .insert_if_missing_threadsafe(ShmCache::default);
            surface.data_map.get::<ShmCache>().expect("inserted above")
        });
        let context_id = self.context_id.clone();

        shm::with_buffer_contents(buffer, |ptr, len, data| {
            let format = shm::shm_format_to_fourcc(data.format)
                .ok_or(SkiaVkError::UnsupportedFormat(Fourcc::Argb8888))?;
            let stride = data.stride as usize;
            let size = Size::<i32, Buffer>::from((data.width, data.height));
            let offset = data.offset as usize;
            let expected = stride * data.height as usize;
            if len < offset + expected {
                return Err(SkiaVkError::BufferSize {
                    expected: offset + expected,
                    got: len,
                });
            }
            // SAFETY: the pool mapping holds `len` bytes at `ptr` for the
            // duration of this closure, and `offset + expected <= len`.
            let bytes = unsafe { std::slice::from_raw_parts(ptr.add(offset), expected) };

            let mut cached = cache.map(|cache| cache.0.lock().unwrap_or_else(|e| e.into_inner()));
            let reusable = cached.as_ref().and_then(|cached| {
                cached.as_ref().filter(|(id, texture)| {
                    *id == context_id
                        && texture.format == Some(format)
                        && texture.image.width() == size.w
                        && texture.image.height() == size.h
                })
            });
            if let Some((_, texture)) = reusable {
                let mut texture = texture.clone();
                texture.damage = Some(damage.to_vec());
                for rect in damage {
                    let region = rect.intersection(Rectangle::from_size(size));
                    if let Some(region) = region {
                        self.write_memory(&texture, bytes, stride, region)?;
                    }
                }
                return Ok(texture);
            }

            let mut texture = self.upload(bytes, stride, format, size, false)?;
            texture.damage = Some(damage.to_vec());
            if let Some(cached) = cached.as_mut() {
                **cached = Some((context_id.clone(), texture.clone()));
            }
            Ok(texture)
        })?
    }
}

impl Drop for SkiaVkRenderer {
    fn drop(&mut self) {
        if let Some(mut context) = self.context.take() {
            context.flush_submit_and_sync_cpu();
            self.current_target = None;
            self.target_cache.clear();
            self.dmabuf_cache.clear();
            // Skia objects that outlive the renderer (textures kept in
            // surface state) must not touch the device once it is gone.
            context.release_resources_and_abandon();
        }
        // SAFETY: the device is still alive; nothing else submits to it.
        if let Err(err) = unsafe { self.device.vk().device_wait_idle() } {
            tracing::warn!(?err, "waiting for the Vulkan device to go idle failed");
        }
        self.graveyard.clear();
        self.release_plane_textures();
        self.sync_pool.destroy(&self.device);
    }
}

/// Describes `image` to Skia as a foreign-owned image in `layout`.
fn image_info(
    image: &VulkanImage,
    fmt: SkiaFormat,
    layout: skvk::ImageLayout,
    ycbcr: Option<skvk::YcbcrConversionInfo>,
) -> skvk::ImageInfo {
    // SAFETY: the handle is a live image; Skia neither owns nor frees its
    // memory (`Alloc::default()`).
    unsafe {
        skvk::ImageInfo::new(
            image.vk().as_raw() as _,
            skvk::Alloc::default(),
            skvk::ImageTiling::DRM_FORMAT_MODIFIER_EXT,
            layout,
            fmt.skia_vk,
            1,
            vk::QUEUE_FAMILY_FOREIGN_EXT,
            ycbcr,
            None,
            None,
        )
    }
}

/// Retires `target`'s surface and image once the GPU is done with them.
fn retire_target(queue: &RetireQueue, target: &SkiaVkTarget) {
    if let TargetKind::Dmabuf(image) = &target.kind {
        retire(
            queue,
            RetiredHandle::Surface(target.skia_surface.surface.clone()),
            Box::new(image.clone()),
        );
    }
}

/// Writes `region` of `data` (rows of `stride` bytes) into `surface`.
///
/// With `flipped`, the rows of `data` run bottom to top and land mirrored.
fn write_rows(
    surface: &mut skia::Surface,
    info: &skia::ImageInfo,
    data: &[u8],
    stride: usize,
    region: Rectangle<i32, Buffer>,
    flipped: bool,
) -> Result<(), SkiaVkError> {
    let bpp = info.bytes_per_pixel();
    let (x, y) = (region.loc.x as usize, region.loc.y as usize);
    let (w, h) = (region.size.w as usize, region.size.h as usize);
    let row_len = w * bpp;
    let mut rows = Vec::with_capacity(row_len * h);
    for row in 0..h {
        let start = (y + row) * stride + x * bpp;
        let src = data
            .get(start..start + row_len)
            .ok_or(SkiaVkError::BufferSize {
                expected: start + row_len,
                got: data.len(),
            })?;
        rows.extend_from_slice(src);
    }
    let dst_y = if flipped {
        rows = rows
            .chunks_exact(row_len.max(1))
            .rev()
            .flatten()
            .copied()
            .collect();
        info.height() - region.loc.y - region.size.h
    } else {
        region.loc.y
    };
    let region_info = info.with_dimensions((region.size.w, region.size.h));
    let pixmap =
        skia::Pixmap::new(&region_info, &mut rows, row_len).ok_or(SkiaVkError::BufferSize {
            expected: row_len * h,
            got: 0,
        })?;
    surface.write_pixels_from_pixmap(&pixmap, (region.loc.x, dst_y));
    Ok(())
}

impl RendererSuper for SkiaVkRenderer {
    type Error = SkiaVkError;
    type TextureId = SkiaVkTexture;
    type Framebuffer<'buffer> = SkiaVkTarget;
    type Frame<'frame, 'buffer>
        = SkiaVkFrame<'frame>
    where
        'buffer: 'frame;
}

impl Renderer for SkiaVkRenderer {
    fn context_id(&self) -> ContextId<Self::TextureId> {
        self.context_id.clone()
    }

    fn downscale_filter(&mut self, filter: TextureFilter) -> Result<(), Self::Error> {
        self.downscale_filter = filter;
        Ok(())
    }

    fn upscale_filter(&mut self, filter: TextureFilter) -> Result<(), Self::Error> {
        self.upscale_filter = filter;
        Ok(())
    }

    fn set_debug_flags(&mut self, flags: DebugFlags) {
        self.debug_flags = flags;
    }

    fn debug_flags(&self) -> DebugFlags {
        self.debug_flags
    }

    fn render<'frame, 'buffer>(
        &'frame mut self,
        framebuffer: &'frame mut Self::Framebuffer<'buffer>,
        output_size: Size<i32, Physical>,
        _dst_transform: Transform,
    ) -> Result<Self::Frame<'frame, 'buffer>, Self::Error>
    where
        'buffer: 'frame,
    {
        self.current_target = Some(framebuffer.clone());
        Ok(SkiaVkFrame {
            size: output_size,
            skia_surface: framebuffer.skia_surface.clone(),
            target: framebuffer.clone(),
            renderer: self,
        })
    }

    fn wait(&mut self, sync: &SyncPoint) -> Result<(), Self::Error> {
        self.wait_sync(sync)
    }

    fn cleanup_texture_cache(&mut self) -> Result<(), Self::Error> {
        self.dmabuf_cache.retain(|weak, _| !weak.is_gone());
        self.evict_dead_targets();
        self.reap();
        Ok(())
    }
}

impl ImportMem for SkiaVkRenderer {
    fn import_memory(
        &mut self,
        data: &[u8],
        format: Fourcc,
        size: Size<i32, Buffer>,
        flipped: bool,
    ) -> Result<Self::TextureId, Self::Error> {
        let fmt = skia_format(format).ok_or(SkiaVkError::UnsupportedFormat(format))?;
        let stride = fmt.image_info(size.w, size.h).min_row_bytes();
        self.upload(data, stride, format, size, flipped)
    }

    fn update_memory(
        &mut self,
        texture: &Self::TextureId,
        data: &[u8],
        region: Rectangle<i32, Buffer>,
    ) -> Result<(), Self::Error> {
        let stride = texture.image.image_info().min_row_bytes();
        self.write_memory(texture, data, stride, region)
    }

    fn mem_formats(&self) -> Box<dyn Iterator<Item = Fourcc>> {
        Box::new(FOURCCS.iter().copied())
    }
}

impl ImportMemWl for SkiaVkRenderer {
    fn import_shm_buffer(
        &mut self,
        buffer: &WlBuffer,
        surface: Option<&SurfaceData>,
        damage: &[Rectangle<i32, Buffer>],
    ) -> Result<Self::TextureId, Self::Error> {
        self.import_shm(buffer, surface, damage)
    }
}

impl ImportDma for SkiaVkRenderer {
    fn dmabuf_formats(&self) -> FormatSet {
        self.texture_formats.clone()
    }

    fn import_dmabuf(
        &mut self,
        dmabuf: &Dmabuf,
        damage: Option<&[Rectangle<i32, Buffer>]>,
    ) -> Result<Self::TextureId, Self::Error> {
        self.import_dmabuf_texture(dmabuf, damage)
    }
}

impl ImportDmaWl for SkiaVkRenderer {}

impl ExportMem for SkiaVkRenderer {
    type TextureMapping = SkiaVkMapping;

    fn copy_framebuffer(
        &mut self,
        target: &Self::Framebuffer<'_>,
        region: Rectangle<i32, Buffer>,
        format: Fourcc,
    ) -> Result<Self::TextureMapping, Self::Error> {
        let fmt = skia_format(format).ok_or(SkiaVkError::UnsupportedFormat(format))?;
        let info = skia::ImageInfo::new(
            (region.size.w, region.size.h),
            fmt.color_type,
            skia::AlphaType::Premul,
            None,
        );
        let row_bytes = info.min_row_bytes();
        let mut data = vec![0u8; row_bytes * region.size.h.max(0) as usize];
        let mut surface = target.skia_surface.surface.clone();
        let read = surface.read_pixels(&info, &mut data, row_bytes, (region.loc.x, region.loc.y));
        // The read-back moved a dmabuf target out of the foreign queue family.
        self.flush_target(target);
        self.ctx().submit(None);
        if !read {
            return Err(SkiaVkError::Readback);
        }
        Ok(SkiaVkMapping {
            format,
            region,
            data,
        })
    }

    fn copy_texture(
        &mut self,
        texture: &Self::TextureId,
        region: Rectangle<i32, Buffer>,
        format: Fourcc,
    ) -> Result<Self::TextureMapping, Self::Error> {
        let fmt = skia_format(format).ok_or(SkiaVkError::UnsupportedFormat(format))?;
        let info = skia::ImageInfo::new(
            (region.size.w, region.size.h),
            fmt.color_type,
            skia::AlphaType::Premul,
            None,
        );
        let row_bytes = info.min_row_bytes();
        let mut data = vec![0u8; row_bytes * region.size.h.max(0) as usize];
        let read = texture.image.read_pixels_with_context(
            self.ctx(),
            &info,
            &mut data,
            row_bytes,
            (region.loc.x, region.loc.y),
            skia::image::CachingHint::Disallow,
        );
        if !read {
            return Err(SkiaVkError::Readback);
        }
        Ok(SkiaVkMapping {
            format,
            region,
            data,
        })
    }

    fn can_read_texture(&mut self, _texture: &Self::TextureId) -> Result<bool, Self::Error> {
        Ok(true)
    }

    fn map_texture<'a>(
        &mut self,
        texture_mapping: &'a Self::TextureMapping,
    ) -> Result<&'a [u8], Self::Error> {
        Ok(&texture_mapping.data)
    }
}

impl Bind<Dmabuf> for SkiaVkRenderer {
    fn bind(&mut self, dmabuf: &mut Dmabuf) -> Result<SkiaVkTarget, Self::Error> {
        let target = self.dmabuf_target(dmabuf, Some(self.target_pixel_geometry))?;
        self.current_target = Some(target.clone());
        Ok(target)
    }
}

impl Bind<SkiaVkTarget> for SkiaVkRenderer {
    fn bind(&mut self, target: &mut SkiaVkTarget) -> Result<SkiaVkTarget, Self::Error> {
        self.current_target = Some(target.clone());
        Ok(target.clone())
    }
}

impl Offscreen<SkiaVkTarget> for SkiaVkRenderer {
    fn create_buffer(
        &mut self,
        format: Fourcc,
        size: Size<i32, Buffer>,
    ) -> Result<SkiaVkTarget, Self::Error> {
        let fmt = skia_format(format).ok_or(SkiaVkError::UnsupportedFormat(format))?;
        let ctx = self.ctx();
        let surface = surfaces::render_target(
            ctx,
            gpu::Budgeted::Yes,
            &fmt.image_info(size.w, size.h),
            None,
            gpu::SurfaceOrigin::TopLeft,
            Some(&surface_props(skia::PixelGeometry::Unknown)),
            false,
            None,
        )
        .ok_or(SkiaVkError::SurfaceCreation)?;
        Ok(SkiaVkTarget {
            skia_surface: SkiaSurface {
                gr_context: ctx.clone(),
                surface,
            },
            format,
            kind: TargetKind::Offscreen,
        })
    }
}

impl Blit for SkiaVkRenderer {
    fn blit(
        &mut self,
        from: &SkiaVkTarget,
        to: &mut SkiaVkTarget,
        src: Rectangle<i32, Physical>,
        dst: Rectangle<i32, Physical>,
        filter: TextureFilter,
    ) -> Result<SyncPoint, Self::Error> {
        self.copy_between(from, to, src, dst, filter)?;
        self.submit_target(to)
    }
}
