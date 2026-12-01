//! The ask log: the conversation, wrapped to the card.
//!
//! Laid out here as lines, and painted by the view a band at a time. Requests,
//! tool calls and notes are plain text; the agent's answer is Markdown, read
//! with [`otto_md_kit`] and wrapped by the toolkit's document layout, so its
//! headings, lists and code look like a document rather than like its source.
//! The launcher lays it out again whenever the conversation changes, which is
//! at most once per pass of its loop however many pieces of text arrived in
//! between.

use std::path::{Path, PathBuf};

use otto_kit::preview::document;
use otto_kit::typography::{styles, wrap, TextStyle};

use crate::chat::transcript::{Attachment, Picture, Said};

/// Height of one line of plain text in the log.
pub const LINE_H: f32 = 21.0;

/// Size of the log's text: what the person asked and what the agent
/// answered, both sides of it. The answer is laid out by the toolkit's
/// document, which is told this size too, so one side of the conversation is
/// never quietly smaller than the other.
pub const TEXT: f32 = 14.0;

/// The prose style of an answer: the toolkit's medium body, at the log's
/// size, so the conversation holds up on a frosted panel.
pub fn body() -> TextStyle {
    TextStyle {
        size: TEXT,
        ..styles::BODY_MEDIUM
    }
}

/// Height of one line of a note, which is set smaller than the conversation.
pub const NOTE_LINE_H: f32 = 17.0;

/// Space above an answer, so a heading does not sit on the request.
const ANSWER_PAD: f32 = 6.0;

/// Space below an answer. Less than above it: the tool calls under an answer
/// are a note about it, and sit close enough to read as one.
const ANSWER_PAD_BELOW: f32 = 2.0;

/// The tallest a picture is drawn in the log. A screenshot of a whole display
/// would otherwise push the conversation off the card.
pub const IMAGE_MAX_H: f32 = 320.0;

/// The shortest a picture is drawn, so a favicon-sized one is still a picture
/// and not a line.
const IMAGE_MIN_H: f32 = 24.0;

/// Space above and below a picture.
pub const IMAGE_PAD: f32 = 6.0;

/// Room between a request's words and the edge of its bubble, across.
pub const BUBBLE_PAD_X: f32 = 12.0;

/// Room between a request's words and the edge of its bubble, down.
pub const BUBBLE_PAD_Y: f32 = 6.0;

/// Space under a request's bubble, so what answers it does not crowd it.
pub const BUBBLE_GAP: f32 = 10.0;

/// Height of the footer, which needs a little more than a note line so the
/// mode's pill is not pressed against the lines either side of it.
pub const FOOTER_H: f32 = 22.0;

/// What a collapsed group of tool calls ends with, saying there are more.
pub const ELLIPSIS: &str = " …";

/// How a line of plain text is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    /// A request as it was typed, drawn in its bubble.
    Request,
    /// A question from the agent.
    Prompt,
    /// The agent's words that are not Markdown: a question's detail.
    Answer,
    /// Dimmed: a tool call, what became of a request, or what the agent is
    /// doing now.
    Note,
}

impl Style {
    /// How tall one line of this style is. A note is smaller than the words
    /// it annotates, so the conversation stays the largest thing in the log.
    pub const fn line_h(self) -> f32 {
        match self {
            Style::Note => NOTE_LINE_H,
            Style::Request | Style::Prompt | Style::Answer => LINE_H,
        }
    }
}

/// What a line of the log holds.
#[derive(Clone, Debug)]
pub enum Kind {
    /// One line of plain text, [`LINE_H`] tall.
    Text { text: String, style: Style },
    /// A request, wrapped into `lines` and set in a bubble `width` wide, at
    /// the right of the log like the sent side of a chat. Its height is the
    /// lines plus the bubble's padding, and [`BUBBLE_GAP`] under it.
    Bubble {
        text: String,
        lines: Vec<String>,
        width: f32,
    },
    /// An answer, wrapped as a document. Its lines' tops are relative to the
    /// answer's own top.
    Document(Vec<document::Line>),
    /// The tool calls of one request, grouped into one thing to click.
    /// Collapsed this is the last call with an [`ELLIPSIS`]; expanded it is
    /// every call, in order. `block` is the request the calls belong to,
    /// which is what a click toggles.
    Steps {
        block: usize,
        lines: Vec<String>,
        expanded: bool,
    },
    /// The agent and its mode, closing the log: who is answering, the mode as
    /// a pill, and how to change it.
    Footer {
        agent: String,
        mode: String,
        hint: Option<String>,
    },
    /// Attachments, each with whether it is struck out, drawn as the
    /// attachment list draws them. `pending` ones are going with the next
    /// request, and can be struck out or taken off; the others went with the
    /// request above them.
    Attachments {
        items: Vec<(Attachment, bool)>,
        pending: bool,
    },
    /// A picture the agent sent, scaled into `width` by `height` at the left of
    /// the log, with [`IMAGE_PAD`] above and below it. A picture whose file
    /// cannot be read is a line of its own words instead, so this is only ever
    /// a picture that has a size.
    Image {
        path: PathBuf,
        /// What it is called: shown while it is being read, and what a screen
        /// reader says.
        label: String,
        width: f32,
        height: f32,
    },
}

/// One piece of the log, placed.
#[derive(Clone, Debug)]
pub struct Line {
    /// Top edge, down the log from its first line.
    pub top: f32,
    pub height: f32,
    pub kind: Kind,
}

impl Line {
    /// The line's words, for a screen reader.
    pub fn text(&self) -> String {
        match &self.kind {
            Kind::Text { text, .. } | Kind::Bubble { text, .. } => text.clone(),
            Kind::Steps { lines, .. } => lines.join("\n"),
            Kind::Footer { agent, mode, hint } => {
                let mut said = format!("{agent} · {mode}");
                if let Some(hint) = hint {
                    said.push_str(" · ");
                    said.push_str(hint);
                }
                said
            }
            Kind::Image { label, .. } => format!("picture: {label}"),
            Kind::Attachments { items, .. } => items
                .iter()
                .map(|(item, _)| match item {
                    Attachment::Text(text) => text.clone(),
                    Attachment::File(path) | Attachment::Region(path) => {
                        path.file_name().map_or_else(
                            || path.display().to_string(),
                            |name| name.to_string_lossy().into_owned(),
                        )
                    }
                })
                .collect::<Vec<_>>()
                .join("\n"),
            Kind::Document(lines) => lines
                .iter()
                .map(|line| line.runs.iter().map(|run| run.text.as_str()).collect())
                .collect::<Vec<String>>()
                .join("\n"),
        }
    }
}

/// How tall the log is, top to bottom.
pub fn length(lines: &[Line]) -> f32 {
    lines
        .last()
        .map(|line| line.top + line.height)
        .unwrap_or(0.0)
}

/// One request in the log.
pub struct Block<'a> {
    pub prompt: &'a str,
    /// What went with the request.
    pub attachments: &'a [Attachment],
    /// What the agent answered, in order: Markdown and the pictures it sent.
    pub answer: &'a [Said],
    /// The tool calls the agent made, already allowed or refused.
    pub steps: &'a [String],
    /// Whether the tool calls are open. Closed, they are one line.
    pub steps_expanded: bool,
    /// What the agent asked the person, each request as its lines: open ones
    /// with their question, settled ones with their answers.
    pub inputs: &'a [Vec<(String, Style)>],
    /// The agent's question waiting for an answer: who wants to do what, and
    /// what exactly.
    pub question: Option<(&'a str, &'a str)>,
    /// Under the question, what the tool call would touch: the file, and the
    /// edit to it line by line.
    pub action: &'a [String],
    /// What became of the request, when there is something to say.
    pub note: Option<&'a str>,
}

/// The agent and its mode, closing the log.
pub struct Footer<'a> {
    pub agent: &'a str,
    pub mode: &'a str,
    /// How to change the mode, when there is another to change to.
    pub hint: Option<&'a str>,
}

/// Wraps the conversation into lines no wider than `width`: each request and
/// its attachments, then its answer, tool calls, question and note, a blank
/// line apart from the next request. The log closes with `status`, what the
/// agent is doing now, one note line per line of it, then `pending`, what
/// goes with the next request, and then `footer`.
///
/// `measure` gives the width of a piece of plain text in a line's style.
/// `picture` gives a picture file's own size in pixels, and `None` for one that
/// cannot be read — which is drawn as its name instead. `attachments` gives
/// how tall a list of attachments is, pending or sent.
#[expect(
    clippy::too_many_arguments,
    reason = "the whole log, and how to measure it"
)]
pub fn lay_out(
    blocks: &[Block],
    status: Option<&str>,
    pending: &[(Attachment, bool)],
    footer: Option<Footer>,
    width: f32,
    measure: impl Fn(&str, Style) -> f32,
    picture: impl Fn(&Path) -> Option<(f32, f32)>,
    attachments: impl Fn(&[(Attachment, bool)], bool) -> f32,
) -> Vec<Line> {
    let mut lines = Vec::new();
    let push = |lines: &mut Vec<Line>, text: &str, style: Style| {
        for text in wrap(text, width, |piece| measure(piece, style)) {
            place(lines, style.line_h(), Kind::Text { text, style });
        }
    };
    for (index, block) in blocks.iter().enumerate() {
        if index > 0 {
            blank(&mut lines);
        }
        bubble(&mut lines, block.prompt, width, &measure);
        if !block.attachments.is_empty() {
            let items: Vec<_> = block
                .attachments
                .iter()
                .map(|item| (item.clone(), false))
                .collect();
            let height = attachments(&items, false);
            place(
                &mut lines,
                height,
                Kind::Attachments {
                    items,
                    pending: false,
                },
            );
        }
        for said in block.answer {
            match said {
                Said::Text(markdown) => answer(&mut lines, markdown, width),
                Said::Image(image) => match picture(&image.path) {
                    Some(size) => self::picture(&mut lines, image, size, width),
                    // The file is gone, or is not a picture after all. Its name
                    // says something was there, which beats a gap.
                    None => push(
                        &mut lines,
                        &format!("picture: {}", image.label),
                        Style::Note,
                    ),
                },
            }
        }
        steps(
            &mut lines,
            index,
            block.steps,
            block.steps_expanded,
            width,
            &measure,
        );
        for input in block.inputs.iter().filter(|input| !input.is_empty()) {
            blank(&mut lines);
            for (text, style) in input {
                push(&mut lines, text, *style);
            }
        }
        if let Some((title, detail)) = block.question {
            blank(&mut lines);
            push(&mut lines, title, Style::Prompt);
            push(&mut lines, detail, Style::Answer);
            for line in block.action {
                push(&mut lines, line, Style::Note);
            }
        }
        if let Some(note) = block.note {
            push(&mut lines, note, Style::Note);
        }
    }
    if let Some(status) = status.filter(|status| !status.is_empty()) {
        if !lines.is_empty() {
            blank(&mut lines);
        }
        // A status of several lines, such as what the agent is doing over
        // the agent and its mode, keeps its breaks.
        for line in status.lines() {
            push(&mut lines, line, Style::Note);
        }
    }
    if !pending.is_empty() {
        if !lines.is_empty() {
            blank(&mut lines);
        }
        place(
            &mut lines,
            attachments(pending, true),
            Kind::Attachments {
                items: pending.to_vec(),
                pending: true,
            },
        );
    }
    if let Some(footer) = footer {
        if !lines.is_empty() {
            blank(&mut lines);
        }
        place(
            &mut lines,
            FOOTER_H,
            Kind::Footer {
                agent: footer.agent.to_string(),
                mode: footer.mode.to_string(),
                hint: footer.hint.map(str::to_string),
            },
        );
    }
    lines
}

/// The most lines one tool call takes in the log. A call's title can be a
/// whole script; the log says which call it was, not all of it.
const STEP_LINES: usize = 2;

/// The tool calls of request `block`, as one thing that can be opened.
///
/// Closed, a run of calls is the last of them, on one line, and an ellipsis:
/// the ones above it are how the agent got there, and a conversation should
/// not be mostly the agent's working. One call on its own is that call,
/// plainly — there is nothing to open. Open or alone, each call is its first
/// line, in at most [`STEP_LINES`].
fn steps(
    lines: &mut Vec<Line>,
    block: usize,
    steps: &[String],
    expanded: bool,
    width: f32,
    measure: &impl Fn(&str, Style) -> f32,
) {
    let note =
        |text: &str, most: usize| clipped(text, width, most, |piece| measure(piece, Style::Note));
    // One call is not a group: it is already the only thing there is to see,
    // and a line that opens onto itself is a cheat.
    if let [only] = steps {
        for text in note(only, STEP_LINES) {
            place(
                lines,
                Style::Note.line_h(),
                Kind::Text {
                    text,
                    style: Style::Note,
                },
            );
        }
        return;
    }
    let mut wrapped = Vec::new();
    match steps {
        [] => return,
        _ if expanded => {
            for step in steps {
                wrapped.extend(note(step, STEP_LINES));
            }
        }
        _ => {
            let last = steps.last().map(String::as_str).unwrap_or_default();
            wrapped = clipped(&format!("{last}\n…"), width, 1, |piece| {
                measure(piece, Style::Note)
            });
        }
    }
    if wrapped.is_empty() {
        return;
    }
    let height = wrapped.len() as f32 * Style::Note.line_h();
    place(
        lines,
        height,
        Kind::Steps {
            block,
            lines: wrapped,
            expanded,
        },
    );
}

/// `text` wrapped to `width`, from its first line only and in at most `most`
/// lines; what is left out is said by an ellipsis at the end.
fn clipped(text: &str, width: f32, most: usize, measure: impl Fn(&str) -> f32) -> Vec<String> {
    let first = text.trim().lines().next().unwrap_or_default();
    let more_lines = text.trim().lines().nth(1).is_some();
    let mut wrapped = wrap(first, width, &measure);
    if wrapped.len() <= most && !more_lines {
        return wrapped;
    }
    wrapped.truncate(most);
    let Some(last) = wrapped.last_mut() else {
        return vec![ELLIPSIS.trim_start().to_owned()];
    };
    // Room for the ellipsis, taken from the end of the last line.
    while !last.is_empty() && measure(&format!("{last}{ELLIPSIS}")) > width {
        last.pop();
    }
    let kept = last.trim_end().len();
    last.truncate(kept);
    last.push_str(ELLIPSIS);
    wrapped
}

/// A request in its bubble, wrapped inside the bubble's padding and no wider
/// than its longest line needs.
fn bubble(lines: &mut Vec<Line>, text: &str, width: f32, measure: &impl Fn(&str, Style) -> f32) {
    let wrapped = wrap(text, width - BUBBLE_PAD_X * 2.0, |piece| {
        measure(piece, Style::Request)
    });
    if wrapped.is_empty() {
        return;
    }
    let widest = wrapped
        .iter()
        .map(|line| measure(line, Style::Request))
        .fold(0.0, f32::max);
    let height = wrapped.len() as f32 * Style::Request.line_h() + BUBBLE_PAD_Y * 2.0 + BUBBLE_GAP;
    place(
        lines,
        height,
        Kind::Bubble {
            text: text.to_string(),
            lines: wrapped,
            width: (widest + BUBBLE_PAD_X * 2.0).min(width),
        },
    );
}

/// The answer as a document, under what came before it. An answer still
/// arriving is parsed as far as it goes: an unclosed fence reads as code
/// until the rest of it lands.
fn answer(lines: &mut Vec<Line>, markdown: &str, width: f32) {
    if markdown.trim().is_empty() {
        return;
    }
    let (blocks, _) = otto_md_kit::parse_capped(markdown, otto_md_kit::MAX_BLOCKS);
    let mut wrapped = document::wrap_at(&blocks, width, body());
    let Some(height) = wrapped.last().map(|line| line.top + line.height) else {
        return;
    };
    for line in &mut wrapped {
        line.top += ANSWER_PAD;
    }
    place(
        lines,
        height + ANSWER_PAD + ANSWER_PAD_BELOW,
        Kind::Document(wrapped),
    );
}

/// A picture under what came before it, as large as the log is wide but no
/// taller than [`IMAGE_MAX_H`], keeping its own proportions. `size` is the
/// file's own size in pixels.
fn picture(lines: &mut Vec<Line>, image: &Picture, size: (f32, f32), width: f32) {
    let (natural_w, natural_h) = size;
    if natural_w <= 0.0 || natural_h <= 0.0 {
        return;
    }
    // Never enlarged: a small picture drawn big is a blurred picture.
    let scale = (width / natural_w).min(IMAGE_MAX_H / natural_h).min(1.0);
    let drawn_w = (natural_w * scale).max(1.0);
    let drawn_h = (natural_h * scale).max(IMAGE_MIN_H.min(natural_h));
    place(
        lines,
        drawn_h + IMAGE_PAD * 2.0,
        Kind::Image {
            path: image.path.clone(),
            label: image.label.clone(),
            width: drawn_w,
            height: drawn_h,
        },
    );
}

fn place(lines: &mut Vec<Line>, height: f32, kind: Kind) {
    let top = length(lines);
    lines.push(Line { top, height, kind });
}

fn blank(lines: &mut Vec<Line>) {
    place(
        lines,
        LINE_H,
        Kind::Text {
            text: String::new(),
            style: Style::Answer,
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One point per character, so widths read as character counts.
    fn chars(text: &str) -> f32 {
        text.chars().count() as f32
    }

    /// Each line as its text and how it is drawn, `None` for an answer laid
    /// out as a document.
    fn styled(lines: &[Line]) -> Vec<(String, Option<Style>)> {
        lines
            .iter()
            .map(|line| match &line.kind {
                Kind::Text { text, style } => (text.clone(), Some(*style)),
                Kind::Bubble { text, .. } => (text.clone(), Some(Style::Request)),
                Kind::Steps { .. } => (line.text(), Some(Style::Note)),
                Kind::Document(_)
                | Kind::Image { .. }
                | Kind::Footer { .. }
                | Kind::Attachments { .. } => (line.text(), None),
            })
            .collect()
    }

    fn text(text: &str, style: Style) -> (String, Option<Style>) {
        (text.to_string(), Some(style))
    }

    fn doc(text: &str) -> (String, Option<Style>) {
        (text.to_string(), None)
    }

    /// The answer as the pieces `lay_out` borrows, kept for the rest of the
    /// test process: every block in a test would otherwise need a `let` of its
    /// own to own them, which says nothing about what is being tested.
    fn words(text: &str) -> &'static [Said] {
        let said = match text.is_empty() {
            true => Vec::new(),
            false => vec![Said::Text(text.to_owned())],
        };
        Box::leak(said.into_boxed_slice())
    }

    /// An answer holding one picture, at `path`.
    fn shows(path: &str, label: &str) -> &'static [Said] {
        let picture = crate::chat::transcript::Picture {
            path: PathBuf::from(path),
            label: label.to_owned(),
        };
        Box::leak(vec![Said::Image(picture)].into_boxed_slice())
    }

    /// No picture can be read, which is every test that has none.
    fn no_pictures(_: &Path) -> Option<(f32, f32)> {
        None
    }

    fn block<'a>(prompt: &'a str, answer: &'a [Said], note: Option<&'a str>) -> Block<'a> {
        Block {
            prompt,
            attachments: &[],
            answer,
            steps: &[],
            steps_expanded: false,
            inputs: &[],
            question: None,
            action: &[],
            note,
        }
    }

    /// A call whose title is a script takes two lines in the log, and one
    /// as the last of a closed group, with an ellipsis for the rest.
    #[test]
    fn a_long_tool_call_is_clipped_to_its_first_lines() {
        let script = format!(
            "✓ cd /tmp && cat > a.py <<'EOF' {}\nimport sys\nprint(sys.argv)\nEOF",
            "word ".repeat(40)
        );
        let measure = |text: &str| text.chars().count() as f32 * 6.0;
        let alone = clipped(&script, 300.0, STEP_LINES, measure);
        assert_eq!(alone.len(), 2);
        assert!(alone[1].ends_with(ELLIPSIS));
        assert!(alone.iter().all(|line| measure(line) <= 300.0));
        assert_eq!(clipped("✓ ls\nmore", 300.0, 1, measure), ["✓ ls …"]);
        assert_eq!(clipped("✓ ls", 300.0, 1, measure), ["✓ ls"]);
    }

    #[test]
    fn requests_answers_and_notes_read_in_order_with_the_status_last() {
        let blocks = [
            block("hi", words("Hello"), None),
            block("more", words(""), Some("Queued")),
        ];
        let lines = lay_out(
            &blocks,
            Some("Working…"),
            &[],
            None,
            // Wide enough for the answer's word: one wider than the line
            // is broken across lines.
            200.0,
            |text, _| chars(text),
            no_pictures,
            |_, _| 0.0,
        );
        assert_eq!(
            styled(&lines),
            [
                text("hi", Style::Request),
                doc("Hello"),
                text("", Style::Answer),
                text("more", Style::Request),
                text("Queued", Style::Note),
                text("", Style::Answer),
                text("Working…", Style::Note),
            ]
        );
    }

    #[test]
    fn tool_calls_and_a_question_follow_the_answer() {
        let steps = ["✓ ls".to_string()];
        let action = ["build/".to_string(), "- old".to_string()];
        let blocks = [Block {
            prompt: "tidy up",
            attachments: &[],
            answer: words("Sure"),
            steps: &steps,
            steps_expanded: false,

            inputs: &[],
            question: Some(("Claude wants to run a command", "rm -rf build")),
            action: &action,
            note: None,
        }];
        let lines = lay_out(
            &blocks,
            None,
            &[],
            None,
            40.0,
            |text, _| chars(text),
            no_pictures,
            |_, _| 0.0,
        );
        assert_eq!(
            styled(&lines),
            [
                text("tidy up", Style::Request),
                doc("Sure"),
                text("✓ ls", Style::Note),
                text("", Style::Answer),
                text("Claude wants to run a command", Style::Prompt),
                text("rm -rf build", Style::Answer),
                text("build/", Style::Note),
                text("- old", Style::Note),
            ]
        );
    }

    #[test]
    fn what_the_agent_asked_follows_its_tool_calls() {
        let steps = ["✓ ls".to_string()];
        let inputs = [
            vec![("Which database?: Postgres".to_string(), Style::Note)],
            vec![
                ("Question 2 of 2".to_string(), Style::Note),
                ("Port?".to_string(), Style::Prompt),
            ],
        ];
        let blocks = [Block {
            steps: &steps,
            steps_expanded: false,

            inputs: &inputs,
            ..block("set it up", words(""), None)
        }];
        let lines = lay_out(
            &blocks,
            None,
            &[],
            None,
            40.0,
            |text, _| chars(text),
            no_pictures,
            |_, _| 0.0,
        );
        assert_eq!(
            styled(&lines),
            [
                text("set it up", Style::Request),
                text("✓ ls", Style::Note),
                text("", Style::Answer),
                text("Which database?: Postgres", Style::Note),
                text("", Style::Answer),
                text("Question 2 of 2", Style::Note),
                text("Port?", Style::Prompt),
            ]
        );
    }

    #[test]
    fn attachments_follow_their_request() {
        let notes = [Attachment::File("/tmp/notes.md".into())];
        let blocks = [Block {
            attachments: &notes,
            ..block("summarise", words("Done"), None)
        }];
        let lines = lay_out(
            &blocks,
            None,
            &[],
            None,
            40.0,
            |text, _| chars(text),
            no_pictures,
            |_, _| 0.0,
        );
        assert_eq!(
            styled(&lines),
            [
                text("summarise", Style::Request),
                doc("notes.md"),
                doc("Done"),
            ]
        );
    }

    #[test]
    fn what_goes_next_closes_the_log_over_the_footer() {
        let blocks = [block("hi", words("Hello"), None)];
        let pending = [
            (Attachment::Text("look at this".into()), false),
            (Attachment::File("/tmp/a.png".into()), true),
        ];
        let footer = Footer {
            agent: "Claude",
            mode: "Ask",
            hint: None,
        };
        let lines = lay_out(
            &blocks,
            None,
            &pending,
            Some(footer),
            40.0,
            |text, _| chars(text),
            no_pictures,
            |items, pending| {
                if pending {
                    10.0 * items.len() as f32
                } else {
                    0.0
                }
            },
        );
        let last = &lines[lines.len() - 3];
        assert!(matches!(
            &last.kind,
            Kind::Attachments { items, pending: true } if items[..] == pending[..]
        ));
        assert_eq!(last.height, 20.0);
        assert!(matches!(lines[lines.len() - 1].kind, Kind::Footer { .. }));
    }

    #[test]
    fn each_style_is_measured_as_it_is_drawn() {
        // Questions are drawn wider here, so the same words wrap sooner.
        let blocks = [Block {
            question: Some(("aa bb", "aa bb")),
            ..block("", words(""), None)
        }];
        let lines = lay_out(
            &blocks,
            None,
            &[],
            None,
            5.0,
            |text, style| match style {
                Style::Prompt => chars(text) * 2.0,
                _ => chars(text),
            },
            no_pictures,
            |_, _| 0.0,
        );
        assert_eq!(
            styled(&lines),
            [
                text("", Style::Answer),
                text("aa", Style::Prompt),
                text("bb", Style::Prompt),
                text("aa bb", Style::Answer),
            ]
        );
    }

    #[test]
    fn an_answer_is_read_as_markdown_and_lines_stack() {
        let answer = "# Plan\n\n- one\n- two\n\n```\ncargo build\n```\n";
        let blocks = [block("go", words(answer), Some("Done"))];
        let lines = lay_out(
            &blocks,
            None,
            &[],
            None,
            400.0,
            |text, _| chars(text),
            no_pictures,
            |_, _| 0.0,
        );
        let Kind::Document(doc) = &lines[1].kind else {
            panic!("the answer is a document");
        };
        assert!(doc.len() >= 4, "heading, two items and code");
        assert!(!lines[1].text().contains('#'), "the heading marker is gone");
        // Each line starts where the one above it ends.
        for pair in lines.windows(2) {
            assert_eq!(pair[1].top, pair[0].top + pair[0].height);
        }
        // The note closing the block is a note-sized line.
        assert_eq!(lines[2].height, NOTE_LINE_H);
        assert_eq!(length(&lines), lines[2].top + NOTE_LINE_H);
    }

    /// A block with `steps` tool calls on it, open or closed.
    fn with_steps<'a>(steps: &'a [String], expanded: bool) -> Block<'a> {
        Block {
            prompt: "go",
            attachments: &[],
            answer: words(""),
            steps,
            steps_expanded: expanded,
            inputs: &[],
            question: None,
            action: &[],
            note: None,
        }
    }

    fn calls(texts: &[&str]) -> Vec<String> {
        texts.iter().map(|text| text.to_string()).collect()
    }

    #[test]
    fn a_run_of_tool_calls_closes_to_its_last_one() {
        let steps = calls(&["one", "two", "three"]);
        let lines = lay_out(
            &[with_steps(&steps, false)],
            None,
            &[],
            None,
            400.0,
            |text, _| chars(text),
            no_pictures,
            |_, _| 0.0,
        );
        let Kind::Steps { lines: shown, .. } = &lines[1].kind else {
            panic!("the calls are a group");
        };
        assert_eq!(shown, &[format!("three{ELLIPSIS}")]);
        assert_eq!(lines[1].height, Style::Note.line_h());
    }

    #[test]
    fn an_open_run_of_tool_calls_is_all_of_them() {
        let steps = calls(&["one", "two", "three"]);
        let lines = lay_out(
            &[with_steps(&steps, true)],
            None,
            &[],
            None,
            400.0,
            |text, _| chars(text),
            no_pictures,
            |_, _| 0.0,
        );
        let Kind::Steps {
            lines: shown,
            block,
            expanded,
        } = &lines[1].kind
        else {
            panic!("the calls are a group");
        };
        assert_eq!(shown, &steps);
        assert_eq!((*block, *expanded), (0, true));
        assert_eq!(lines[1].height, Style::Note.line_h() * 3.0);
    }

    #[test]
    fn one_tool_call_is_a_line_and_not_a_group() {
        let steps = calls(&["only"]);
        let lines = lay_out(
            &[with_steps(&steps, false)],
            None,
            &[],
            None,
            400.0,
            |text, _| chars(text),
            no_pictures,
            |_, _| 0.0,
        );
        assert_eq!(styled(&lines)[1], text("only", Style::Note));
    }

    #[test]
    fn the_footer_closes_the_log_as_its_own_line() {
        let footer = Footer {
            agent: "@Otto",
            mode: "Accept edits",
            hint: Some("(Shift+Tab to switch)"),
        };
        let lines = lay_out(
            &[block("go", words(""), None)],
            None,
            &[],
            Some(footer),
            400.0,
            |text, _| chars(text),
            no_pictures,
            |_, _| 0.0,
        );
        let last = lines.last().expect("the footer is a line");
        let Kind::Footer { agent, mode, hint } = &last.kind else {
            panic!("the log closes with the footer");
        };
        assert_eq!((agent.as_str(), mode.as_str()), ("@Otto", "Accept edits"));
        assert_eq!(hint.as_deref(), Some("(Shift+Tab to switch)"));
        assert_eq!(last.height, FOOTER_H);
    }

    #[test]
    fn a_request_wraps_inside_its_bubble_and_fits_its_words() {
        let blocks = [block("aaaa bb", words(""), None)];
        let width = 4.0 + BUBBLE_PAD_X * 2.0;
        let lines = lay_out(
            &blocks,
            None,
            &[],
            None,
            width,
            |text, _| chars(text),
            no_pictures,
            |_, _| 0.0,
        );
        let Kind::Bubble {
            lines: wrapped,
            width: bubble,
            ..
        } = &lines[0].kind
        else {
            panic!("the request is a bubble");
        };
        assert_eq!(wrapped, &["aaaa", "bb"]);
        assert_eq!(*bubble, width);
        assert_eq!(
            lines[0].height,
            LINE_H * 2.0 + BUBBLE_PAD_Y * 2.0 + BUBBLE_GAP
        );

        let lines = lay_out(
            &[block("bb", words(""), None)],
            None,
            &[],
            None,
            400.0,
            |text, _| chars(text),
            no_pictures,
            |_, _| 0.0,
        );
        let Kind::Bubble { width: bubble, .. } = &lines[0].kind else {
            panic!("the request is a bubble");
        };
        assert_eq!(*bubble, 2.0 + BUBBLE_PAD_X * 2.0);
    }

    /// A picture fills the card's width, keeps its proportions and is never
    /// enlarged: the log is a column, and a blurred picture is worse than a
    /// small one.
    #[test]
    fn a_picture_is_scaled_into_the_card_and_keeps_its_proportions() {
        let blocks = [block("draw", shows("/tmp/wide.png", "wide"), None)];
        // Twice as wide as the log, so it is halved.
        let lines = lay_out(
            &blocks,
            None,
            &[],
            None,
            200.0,
            |text, _| chars(text),
            |_| Some((400.0, 300.0)),
            |_, _| 0.0,
        );
        let Kind::Image { width, height, .. } = &lines[1].kind else {
            panic!("the answer is a picture: {:?}", lines[1].kind);
        };
        assert_eq!((*width, *height), (200.0, 150.0));
        assert_eq!(lines[1].height, 150.0 + IMAGE_PAD * 2.0);

        // A picture smaller than the card is drawn at its own size.
        let lines = lay_out(
            &blocks,
            None,
            &[],
            None,
            200.0,
            |text, _| chars(text),
            |_| Some((40.0, 30.0)),
            |_, _| 0.0,
        );
        let Kind::Image { width, height, .. } = &lines[1].kind else {
            panic!("the answer is a picture");
        };
        assert_eq!((*width, *height), (40.0, 30.0));

        // A picture taller than it is wide is capped by its height.
        let lines = lay_out(
            &blocks,
            None,
            &[],
            None,
            400.0,
            |text, _| chars(text),
            |_| Some((100.0, 1000.0)),
            |_, _| 0.0,
        );
        let Kind::Image { width, height, .. } = &lines[1].kind else {
            panic!("the answer is a picture");
        };
        assert_eq!(*height, IMAGE_MAX_H);
        assert_eq!(*width, IMAGE_MAX_H / 10.0);
    }

    /// A picture whose file has gone — the service trims its cache — is its
    /// name, so the answer still says something was there.
    #[test]
    fn a_picture_that_cannot_be_read_is_its_name() {
        let blocks = [block("draw", shows("/tmp/gone.png", "mock up"), None)];
        let lines = lay_out(
            &blocks,
            None,
            &[],
            None,
            200.0,
            |text, _| chars(text),
            no_pictures,
            |_, _| 0.0,
        );
        assert_eq!(
            styled(&lines),
            [
                text("draw", Style::Request),
                text("picture: mock up", Style::Note),
            ]
        );
    }

    /// The picture is a line of the log like any other, so what follows it
    /// starts where it ends.
    #[test]
    fn what_follows_a_picture_starts_below_it() {
        let answer = Box::leak(
            vec![
                Said::Text("here:".to_owned()),
                Said::Image(crate::chat::transcript::Picture {
                    path: PathBuf::from("/tmp/shot.png"),
                    label: "shot".to_owned(),
                }),
                Said::Text("that is all".to_owned()),
            ]
            .into_boxed_slice(),
        );
        let blocks = [block("draw", answer, None)];
        let lines = lay_out(
            &blocks,
            None,
            &[],
            None,
            200.0,
            |text, _| chars(text),
            |_| Some((100.0, 50.0)),
            |_, _| 0.0,
        );
        assert!(
            matches!(lines[2].kind, Kind::Image { .. }),
            "{:?}",
            lines[2].kind
        );
        for pair in lines.windows(2) {
            assert_eq!(pair[1].top, pair[0].top + pair[0].height);
        }
        assert_eq!(lines.len(), 4, "request, words, picture, words");
    }

    #[test]
    fn an_answer_not_started_takes_no_room() {
        let blocks = [block("go", words(""), None)];
        let lines = lay_out(
            &blocks,
            None,
            &[],
            None,
            400.0,
            |text, _| chars(text),
            no_pictures,
            |_, _| 0.0,
        );
        assert_eq!(styled(&lines), [text("go", Style::Request)]);
    }
}
