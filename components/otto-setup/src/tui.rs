//! The interactive setup: a welcome that says what it is for, then three
//! pages: what runs the sessions and the agents to add and who they are,
//! what they require (herdr and the agents' own programs, or Node.js and the
//! ACP adapters), and the steps that follow with Apply. Every row opens its
//! instructions, or a preview of exactly what it will write or run.
//!
//! The look and the terminal are `otto-term-kit`'s, shared with
//! `otto-msg doctor`.

// Rust guideline compliant 2026-02-21

use std::io;

use otto_agents_client::harness::{self, Harness};
use otto_term_kit::style::{BOLD, CYAN, DIM, GREEN, RED, REVERSE, YELLOW};
use otto_term_kit::{printable, Key, Spans, Terminal};

use crate::apply::{self, Outcome};
use crate::guide;
use crate::plan::{self, Choices, Readiness, State, Step, Studio, HARNESSES};
use crate::probe::{Backend, Facts};

/// How often the loop wakes without input to notice a resize.
const RESIZE_POLL_MS: i32 = 250;

/// Width of the title column.
const TITLE_WIDTH: usize = 18;

/// The pages, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Agents,
    Requirements,
    Review,
}

impl Page {
    const ALL: [Page; 3] = [Page::Agents, Page::Requirements, Page::Review];

    fn title(self) -> &'static str {
        match self {
            Page::Agents => "Agents",
            Page::Requirements => "Requirements",
            Page::Review => "Review",
        }
    }

    fn intro(self) -> &'static str {
        match self {
            Page::Agents => " Which agents should Otto use? Enter shows what each one needs.",
            Page::Requirements => " What the agents need to run. Enter shows how to install each.",
            Page::Review => " What setup found, and what Apply will change. Enter shows details.",
        }
    }

    /// The status line a page starts with.
    fn hint(self) -> &'static str {
        match self {
            Page::Review => "Nothing changes until you press Apply.",
            _ => "Nothing changes until you press Apply on Review. Tab for the next page.",
        }
    }

    fn step(self, by: isize) -> Page {
        let at = Page::ALL.iter().position(|p| *p == self).unwrap_or(0) as isize;
        Page::ALL[(at + by).clamp(0, Page::ALL.len() as isize - 1) as usize]
    }
}

/// One row of a page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Row {
    Sessions,
    Harness(Harness),
    Otto,
    Studio,
    Herdr,
    Programs,
    Node,
    Adapters,
    Skills,
    Profiles,
    StatusReport,
    Step(usize),
    Apply,
}

/// What is on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum View {
    /// What setup is for, and the topics to set up; `cursor` is a topic.
    Welcome { cursor: usize },
    /// A page of rows.
    List,
    /// A row's text, scrolled down by `scroll` lines.
    Text { row: Row, scroll: usize },
    /// What Apply did; `cursor` is an outcome.
    Results { cursor: usize },
    /// One outcome's log.
    Log { index: usize, scroll: usize },
}

struct App {
    facts: Facts,
    choices: Choices,
    steps: Vec<Step>,
    outcomes: Vec<Outcome>,
    page: Page,
    cursor: usize,
    view: View,
    status: String,
}

/// What the loop does after a key.
enum Flow {
    Continue,
    Quit,
    Apply,
}

/// Runs the interface until the user quits.
///
/// # Errors
///
/// Fails when the terminal cannot be set up, read or written.
pub fn run(facts: Facts) -> io::Result<()> {
    let mut terminal = Terminal::enter()?;
    let choices = Choices::initial(&facts);
    let steps = plan::steps(&facts, &choices);
    let mut app = App {
        facts,
        choices,
        steps,
        outcomes: Vec::new(),
        page: Page::Agents,
        cursor: 0,
        view: View::Welcome { cursor: 0 },
        status: Page::Agents.hint().into(),
    };
    let mut drawn_size = None;
    let mut dirty = true;
    loop {
        let size = otto_term_kit::size();
        if dirty || drawn_size != Some(size) {
            terminal.draw(&app.frame(size))?;
            drawn_size = Some(size);
            dirty = false;
        }
        for key in terminal.keys(RESIZE_POLL_MS)? {
            dirty = true;
            match app.handle(key, size) {
                Flow::Continue => {}
                Flow::Quit => return Ok(()),
                Flow::Apply => {
                    app.status = "Applying…".into();
                    terminal.draw(&app.frame(size))?;
                    app.apply();
                }
            }
        }
    }
}

impl App {
    fn rows(&self) -> Vec<Row> {
        // What the agents require depends on what runs the sessions.
        let required = match self.choices.backend {
            Backend::Herdr => [Row::Herdr, Row::Programs],
            Backend::Acp => [Row::Node, Row::Adapters],
        };
        match self.page {
            Page::Agents => [Row::Sessions]
                .into_iter()
                .chain(HARNESSES.into_iter().map(Row::Harness))
                .chain([Row::Otto, Row::Studio])
                .collect(),
            Page::Requirements => required.to_vec(),
            Page::Review => required
                .into_iter()
                .chain([Row::Skills, Row::Profiles])
                .chain(plan::status_report(&self.facts, &self.choices).map(|_| Row::StatusReport))
                .chain((0..self.steps.len()).map(Row::Step))
                .chain([Row::Apply])
                .collect(),
        }
    }

    /// The agent programs missing in herdr, which herdr starts.
    fn programs_missing(&self) -> Vec<&'static str> {
        plan::agent_programs(&self.facts, &self.choices)
            .into_iter()
            .filter(|p| !self.facts.found.contains_key(*p))
            .collect()
    }

    /// What the user has to fix by hand: a required program missing, or a
    /// skill whose name something of theirs has taken.
    fn to_fix(&self) -> usize {
        let required = match self.choices.backend {
            Backend::Herdr => {
                plan::herdr_missing(&self.facts).len() + self.programs_missing().len()
            }
            Backend::Acp => {
                let node = usize::from(plan::node(&self.facts) != plan::Node::Ok);
                let adapters = plan::adapters(&self.facts, &self.choices)
                    .iter()
                    .filter(|(_, state)| *state == plan::Adapter::Missing)
                    .count();
                node + adapters
            }
        };
        let skills = plan::skills(&self.facts)
            .iter()
            .filter(|s| s.in_the_way())
            .count();
        required + skills
    }

    fn todo(&self) -> usize {
        self.steps.iter().filter(|s| s.state == State::Todo).count()
    }

    fn replan(&mut self) {
        self.steps = plan::steps(&self.facts, &self.choices);
    }

    fn apply(&mut self) {
        self.outcomes = apply::run(&self.steps);
        self.facts = Facts::read();
        let facts = &self.facts;
        self.choices.picks.retain(|h| !facts.configured.contains(h));
        self.replan();
        let failed = self.outcomes.iter().any(|o| !o.ok);
        self.status = if failed {
            "A step did not work. Enter shows what it printed.".into()
        } else {
            "Done. Try it in Ask, or run otto-ask. Settings › Agents has the rest.".into()
        };
        self.view = View::Results { cursor: 0 };
    }

    fn go(&mut self, page: Page) {
        if Page::ALL.iter().any(|p| p.hint() == self.status) {
            self.status = page.hint().into();
        }
        if page != self.page {
            self.page = page;
            self.cursor = 0;
        }
    }

    fn handle(&mut self, key: Key, (_, rows): (usize, usize)) -> Flow {
        if key == Key::Interrupt {
            return Flow::Quit;
        }
        let page = rows.saturating_sub(4).max(1);
        match self.view {
            View::Welcome { cursor } => {
                let last = TOPICS.len() - 1;
                match key {
                    Key::Up | Key::Char('k') => {
                        self.view = View::Welcome {
                            cursor: cursor.saturating_sub(1),
                        }
                    }
                    Key::Down | Key::Char('j') => {
                        self.view = View::Welcome {
                            cursor: (cursor + 1).min(last),
                        }
                    }
                    // One topic so far: the agents' pages.
                    Key::Enter | Key::Tab | Key::Right | Key::Char(' ') => self.view = View::List,
                    Key::Esc | Key::Char('q') => return Flow::Quit,
                    _ => {}
                }
            }
            View::List => return self.handle_list(key),
            View::Text { row, scroll } => {
                let total = self.text(row).lines().count();
                self.view = match scrolled(key, scroll, page, total) {
                    Some(scroll) => View::Text { row, scroll },
                    None => View::List,
                };
            }
            View::Results { cursor } => {
                let last = self.outcomes.len().saturating_sub(1);
                match key {
                    Key::Up | Key::Char('k') => {
                        self.view = View::Results {
                            cursor: cursor.saturating_sub(1),
                        }
                    }
                    Key::Down | Key::Char('j') => {
                        self.view = View::Results {
                            cursor: (cursor + 1).min(last),
                        }
                    }
                    Key::Enter | Key::Char('v') if !self.outcomes.is_empty() => {
                        self.view = View::Log {
                            index: cursor,
                            scroll: 0,
                        }
                    }
                    Key::Esc | Key::Char('b') => self.view = View::List,
                    Key::Char('q') => return Flow::Quit,
                    _ => {}
                }
            }
            View::Log { index, scroll } => {
                let total = self.outcomes[index].log.lines().count();
                self.view = match scrolled(key, scroll, page, total) {
                    Some(scroll) => View::Log { index, scroll },
                    None => View::Results { cursor: index },
                };
            }
        }
        Flow::Continue
    }

    fn handle_list(&mut self, key: Key) -> Flow {
        let rows = self.rows();
        let last = rows.len() - 1;
        let row = rows[self.cursor.min(last)];
        match key {
            Key::Up | Key::Char('k') => self.cursor = self.cursor.saturating_sub(1),
            Key::Down | Key::Char('j') => self.cursor = (self.cursor + 1).min(last),
            Key::Home | Key::Char('g') => self.cursor = 0,
            Key::End | Key::Char('G') => self.cursor = last,
            Key::Tab | Key::Right => self.go(self.page.step(1)),
            Key::BackTab | Key::Left if self.page == Page::Agents => {
                self.view = View::Welcome { cursor: 0 }
            }
            Key::BackTab | Key::Left => self.go(self.page.step(-1)),
            Key::Char(' ') | Key::Char('x') => self.toggle(row),
            Key::Enter | Key::Char('v') => match row {
                Row::Apply => return self.try_apply(),
                _ => self.view = View::Text { row, scroll: 0 },
            },
            Key::Char('a') => return self.try_apply(),
            Key::Char('r') if !self.outcomes.is_empty() => {
                self.view = View::Results { cursor: 0 };
            }
            Key::Esc | Key::Char('q') => return Flow::Quit,
            _ => {}
        }
        Flow::Continue
    }

    fn toggle(&mut self, row: Row) {
        match row {
            Row::Sessions => {
                if let Some(backend) = self.facts.backend {
                    self.status = format!(
                        "agents.toml says {}. Settings › Agents › Sessions run in changes it.",
                        backend.label()
                    );
                    return;
                }
                let other = match self.choices.backend {
                    Backend::Herdr => Backend::Acp,
                    Backend::Acp => Backend::Herdr,
                };
                self.choices.set_backend(&self.facts, other);
                self.status = match other {
                    Backend::Herdr => "Sessions run in herdr: Claude Code, pi and OpenCode.".into(),
                    Backend::Acp => "Sessions run in Otto: every agent, over ACP.".into(),
                };
                self.replan();
            }
            Row::Harness(harness) => {
                match plan::readiness(&self.facts, self.choices.backend, harness) {
                    Readiness::Configured => {
                        self.status =
                            "Already added. Settings › Agents changes or removes it.".into();
                    }
                    Readiness::OttoOnly => {
                        self.status = format!(
                            "herdr doesn't run {}. Switch Sessions run in to Otto to add it.",
                            harness.name().unwrap_or_default()
                        );
                    }
                    Readiness::Missing(missing) => {
                        self.status = format!(
                            "Needs {}. Enter shows how to install it.",
                            missing.join(", ")
                        );
                    }
                    Readiness::Ready(_) => {
                        let picks = &mut self.choices.picks;
                        if let Some(at) = picks.iter().position(|h| *h == harness) {
                            picks.remove(at);
                            if harness == Harness::Claude
                                && self.choices.studio
                                && plan::studio(&self.facts, &self.choices) != Studio::Ready
                            {
                                self.choices.studio = false;
                                self.status =
                                    "Studio needs Claude Code, so it is unticked too.".into();
                            }
                        } else {
                            picks.push(harness);
                            // Keep the list order, so the file does too.
                            picks.sort_by_key(|h| HARNESSES.iter().position(|x| x == h));
                        }
                        self.replan();
                    }
                }
            }
            Row::Otto => {
                if self.facts.instructions.iter().any(|n| n == harness::OTTO) {
                    self.choices.otto = !self.choices.otto;
                    self.replan();
                } else {
                    self.status = "Otto's agent files are missing. Enter shows more.".into();
                }
            }
            Row::Studio => self.toggle_studio(),
            Row::Herdr | Row::Programs | Row::Node | Row::Adapters => {
                self.status = "Setup does not install programs. Enter shows the commands.".into();
            }
            Row::Skills | Row::Profiles | Row::StatusReport => {
                self.status = "Apply does this. Enter shows the details.".into();
            }
            Row::Step(index) if self.steps[index].title == plan::REWRITE => {
                self.choices.rewrite = !self.choices.rewrite;
                self.status = if self.choices.rewrite {
                    "Apply rewrites them, after backing up agents.toml.".into()
                } else {
                    "Your agents stay as they are.".into()
                };
                self.replan();
            }
            Row::Step(_) | Row::Apply => {}
        }
    }

    fn toggle_studio(&mut self) {
        if self.choices.studio {
            self.choices.studio = false;
            return;
        }
        match plan::studio(&self.facts, &self.choices) {
            Studio::Unavailable => {
                self.status = "Studio's files are missing. Enter shows more.".into();
            }
            Studio::Ready => self.choices.studio = true,
            Studio::NeedsClaude => {
                if matches!(
                    plan::readiness(&self.facts, self.choices.backend, Harness::Claude),
                    Readiness::Ready(_)
                ) {
                    self.choices.picks.insert(0, Harness::Claude);
                    self.choices.studio = true;
                    self.status = "Studio needs Claude Code, so it is ticked too.".into();
                    self.replan();
                } else {
                    self.status =
                        "Studio needs Claude Code, which is not installed. Enter on Claude Code shows how."
                            .into();
                }
            }
        }
    }

    fn try_apply(&mut self) -> Flow {
        if self.todo() == 0 {
            self.status = "Nothing to apply.".into();
            return Flow::Continue;
        }
        Flow::Apply
    }

    /// The instructions or preview a row opens.
    fn text(&self, row: Row) -> String {
        match row {
            Row::Sessions => guide::sessions(&self.facts, &self.choices),
            Row::Harness(harness) => guide::harness(&self.facts, &self.choices, harness),
            Row::Otto => guide::otto(&self.facts),
            Row::Studio => guide::studio(&self.facts, &self.choices),
            Row::Herdr => guide::herdr(&self.facts),
            Row::Programs => guide::programs(&self.facts, &self.choices),
            Row::Node => guide::node(&self.facts),
            Row::Adapters => guide::adapters(&self.facts),
            Row::Skills => guide::skills(&self.facts),
            Row::Profiles => guide::profiles(&self.facts, &self.choices),
            Row::StatusReport => guide::status_report(&self.facts, &self.choices),
            Row::Step(index) if self.steps[index].title == plan::REWRITE => {
                guide::rewrite(&self.facts, &self.choices)
            }
            Row::Step(index) => {
                let step = &self.steps[index];
                if step.detail.is_empty() {
                    step.summary.clone()
                } else {
                    step.detail.clone()
                }
            }
            Row::Apply => String::new(),
        }
    }

    fn row_title(&self, row: Row) -> String {
        match row {
            Row::Sessions => "Sessions run in".into(),
            Row::Harness(h) => h.name().unwrap_or_default().to_owned(),
            Row::Otto => "Otto".into(),
            Row::Studio => "Studio".into(),
            Row::Herdr => "herdr".into(),
            Row::Programs => "Agent programs".into(),
            Row::Node => "Node.js".into(),
            Row::Adapters => "Agent adapters".into(),
            Row::Skills => "Otto's skills".into(),
            Row::Profiles => "Agent profiles".into(),
            Row::StatusReport => "OpenCode status".into(),
            Row::Step(index) => self.steps[index].title.into(),
            Row::Apply => "Apply".into(),
        }
    }

    fn frame(&self, (cols, rows): (usize, usize)) -> String {
        let lines = match self.view {
            View::Welcome { cursor } => self.welcome_lines(cursor, cols, rows),
            View::List => self.list_lines(cols, rows),
            View::Text { row, scroll } => {
                let content: Vec<String> = self.text(row).lines().map(printable).collect();
                self.scroll_frame(&self.row_title(row), &content, scroll, cols, rows)
            }
            View::Results { cursor } => self.results_lines(cursor, cols, rows),
            View::Log { index, scroll } => {
                let content: Vec<String> =
                    self.outcomes[index].log.lines().map(printable).collect();
                self.scroll_frame(self.outcomes[index].title, &content, scroll, cols, rows)
            }
        };
        otto_term_kit::compose(&lines, rows)
    }

    fn header(&self, cols: usize, crumb: Option<&str>) -> String {
        let todo = self.todo();
        let fix = self.to_fix();
        let right = match (fix, todo) {
            (0, 0) => (GREEN, "nothing to apply ".to_owned()),
            (0, todo) => (YELLOW, format!("{todo} to apply ")),
            (fix, 0) => (RED, format!("{fix} to fix ")),
            (fix, todo) => (RED, format!("{fix} to fix · {todo} to apply ")),
        };
        // The pages are the agents' for now, the one topic.
        let crumb = match (self.view, crumb) {
            (View::Welcome { .. }, _) => None,
            (_, None) => Some(TOPICS[0].0.to_owned()),
            (_, Some(crumb)) => Some(format!("{}  ›  {crumb}", TOPICS[0].0)),
        };
        otto_term_kit::header(cols, "setup", crumb.as_deref(), Some((right.0, &right.1)))
    }

    fn welcome_lines(&self, cursor: usize, cols: usize, rows: usize) -> Vec<String> {
        let mut lines = vec![
            self.header(cols, None),
            otto_term_kit::rule(cols),
            String::new(),
            plain_styled(cols, BOLD, " Set up Otto"),
            String::new(),
        ];
        lines.extend(WELCOME.lines().map(|line| plain(cols, &format!(" {line}"))));
        lines.push(String::new());
        lines.push(plain_styled(cols, BOLD, " What do you want to set up?"));
        lines.push(String::new());
        for (i, (title, note)) in TOPICS.iter().enumerate() {
            let selected = cursor == i;
            let base = if selected { REVERSE } else { "" };
            let mut line = Spans::new(cols);
            line.push(base, if selected { " ▸ " } else { "   " });
            line.push(&format!("{base}{BOLD}"), &format!("{title:<TITLE_WIDTH$}"));
            line.push(&format!("{base}{DIM}"), &format!(" {note}"));
            if selected {
                line.fill(REVERSE);
            }
            lines.push(line.finish());
        }
        while lines.len() + 1 < rows {
            lines.push(String::new());
        }
        lines.push(plain_styled(cols, DIM, " ↑↓ move  enter choose  q quit"));
        lines
    }

    /// The page tabs, the current one highlighted.
    fn tabs(&self, cols: usize) -> String {
        let mut line = Spans::new(cols);
        line.push("", " ");
        for (i, page) in Page::ALL.into_iter().enumerate() {
            if i > 0 {
                line.push(DIM, " · ");
            }
            let style = if page == self.page {
                format!("{REVERSE}{BOLD}")
            } else {
                DIM.to_owned()
            };
            line.push(&style, &format!(" {}. {} ", i + 1, page.title()));
        }
        line.finish()
    }

    fn list_lines(&self, cols: usize, rows: usize) -> Vec<String> {
        let mut lines = vec![
            self.header(cols, None),
            otto_term_kit::rule(cols),
            self.tabs(cols),
            String::new(),
            plain(cols, self.page.intro()),
            String::new(),
        ];
        let items = self.rows();
        for (i, row) in items.iter().enumerate() {
            let heading = match (self.page, row) {
                (_, Row::Sessions) => Some(" Sessions"),
                (_, Row::Harness(Harness::Claude)) => Some(" Agents"),
                (_, Row::Otto) => Some(" Also set up"),
                (Page::Requirements, _) if i == 0 => Some(" Required"),
                (Page::Review, _) if i == 0 => Some(" Found"),
                (Page::Review, Row::Step(0)) => Some(" Apply will"),
                _ => None,
            };
            if let Some(heading) = heading {
                if i > 0 {
                    lines.push(String::new());
                }
                lines.push(plain_styled(cols, BOLD, heading));
            }
            if *row == Row::Apply {
                lines.push(String::new());
            }
            lines.push(self.row_line(*row, self.cursor == i, cols));
        }
        // On a short terminal the gap goes first, so the help line stays.
        if lines.len() + 3 <= rows {
            lines.push(String::new());
        }
        lines.push(plain(cols, &format!(" {}", self.status)));
        while lines.len() + 1 < rows {
            lines.push(String::new());
        }
        let help = match self.page {
            Page::Agents => " ↑↓ move  space tick or switch  enter details  tab next  q quit",
            Page::Requirements => " ↑↓ move  space tick  enter details  tab next  q quit",
            Page::Review if self.steps.iter().any(|s| s.title == plan::REWRITE) => {
                " ↑↓ move  space tick  enter details  a apply  tab back  q quit"
            }
            Page::Review => " ↑↓ move  enter details  a apply  tab back  q quit",
        };
        let mut help = help.to_owned();
        if !self.outcomes.is_empty() {
            help.push_str("  r results");
        }
        lines.push(plain_styled(cols, DIM, &help));
        lines
    }

    fn row_line(&self, row: Row, selected: bool, cols: usize) -> String {
        let base = if selected { REVERSE } else { "" };
        let mut line = Spans::new(cols);
        line.push(base, if selected { " ▸ " } else { "   " });
        let title = self.row_title(row);
        let (mark, mark_style, note, note_style): (&str, &str, String, &str) = match row {
            Row::Sessions => {
                let label = self.choices.backend.label();
                let why = match (self.facts.backend, plan::automatic(&self.facts)) {
                    (Some(_), _) => "set in agents.toml".to_owned(),
                    (None, auto) if auto == self.choices.backend => match auto {
                        Backend::Herdr => "since herdr is installed".to_owned(),
                        Backend::Acp => "since herdr isn't installed".to_owned(),
                    },
                    (None, _) => "chosen here · Apply writes it".to_owned(),
                };
                let what = match self.choices.backend {
                    Backend::Herdr => "Claude Code, pi and OpenCode",
                    Backend::Acp => "every agent",
                };
                let mark = if self.facts.backend.is_some() {
                    " · "
                } else {
                    " ⇄ "
                };
                (mark, GREEN, format!("{label}, {why} · {what}"), DIM)
            }
            Row::Harness(harness) => {
                match plan::readiness(&self.facts, self.choices.backend, harness) {
                    Readiness::Configured
                        if self.choices.backend == Backend::Herdr
                            && harness.herdr_program().is_none() =>
                    {
                        (
                            "[x]",
                            DIM,
                            "already added · runs only in Otto".into(),
                            YELLOW,
                        )
                    }
                    Readiness::Configured => ("[x]", GREEN, "already added".into(), DIM),
                    Readiness::OttoOnly => {
                        ("[ ]", DIM, "runs only in Otto, not in herdr".into(), DIM)
                    }
                    Readiness::Ready(path) => {
                        let mark = if self.choices.picks.contains(&harness) {
                            "[x]"
                        } else {
                            "[ ]"
                        };
                        (mark, GREEN, self.facts.shown(&path), DIM)
                    }
                    Readiness::Missing(missing) => {
                        ("[ ]", DIM, format!("needs {}", missing.join(", ")), YELLOW)
                    }
                }
            }
            Row::Otto => {
                let mark = if self.choices.otto { "[x]" } else { "[ ]" };
                if self.facts.instructions.iter().any(|n| n == harness::OTTO) {
                    (
                        mark,
                        GREEN,
                        "agents answer as Otto and know your desktop".into(),
                        DIM,
                    )
                } else {
                    ("[ ]", DIM, "Otto's agent files are missing".into(), YELLOW)
                }
            }
            Row::Studio => {
                let mark = if self.choices.studio { "[x]" } else { "[ ]" };
                match plan::studio(&self.facts, &self.choices) {
                    Studio::Unavailable => {
                        ("[ ]", DIM, "Studio's files are missing".into(), YELLOW)
                    }
                    Studio::Ready => (
                        mark,
                        GREEN,
                        "chat about and edit the file open in Studio".into(),
                        DIM,
                    ),
                    Studio::NeedsClaude => (
                        mark,
                        GREEN,
                        "chat about the file open in Studio · needs Claude Code".into(),
                        YELLOW,
                    ),
                }
            }
            Row::Herdr => {
                let missing = plan::herdr_missing(&self.facts);
                if missing.is_empty() {
                    (
                        " ✓ ",
                        GREEN,
                        format!("{} found", plan::HERDR_PROGRAMS.join(", ")),
                        DIM,
                    )
                } else {
                    (
                        " ✗ ",
                        RED,
                        format!("missing {} · Enter for how", missing.join(", ")),
                        RED,
                    )
                }
            }
            Row::Programs => {
                let programs = plan::agent_programs(&self.facts, &self.choices);
                let missing = self.programs_missing();
                if programs.is_empty() {
                    (" ✓ ", GREEN, "no agent ticked yet".into(), DIM)
                } else if !missing.is_empty() {
                    (
                        " ✗ ",
                        RED,
                        format!("missing {} · Enter for how", missing.join(", ")),
                        RED,
                    )
                } else {
                    (" ✓ ", GREEN, format!("{} found", programs.join(", ")), DIM)
                }
            }
            Row::Node => match plan::node(&self.facts) {
                plan::Node::Ok => {
                    let version = self.facts.node_version.as_deref().unwrap_or_default();
                    (" ✓ ", GREEN, format!("{version}, with npm and npx"), DIM)
                }
                plan::Node::TooOld(major) => (
                    " ✗ ",
                    RED,
                    format!(
                        "v{major} is too old: needs {} or newer · Enter for how",
                        plan::NODE_MIN
                    ),
                    RED,
                ),
                plan::Node::Missing => (" ✗ ", RED, "not installed · Enter for how".into(), RED),
            },
            Row::Adapters => {
                let adapters = plan::adapters(&self.facts, &self.choices);
                let named = |want: plan::Adapter| -> Vec<&str> {
                    adapters
                        .iter()
                        .filter(|(_, state)| *state == want)
                        .filter_map(|(h, _)| h.adapter().map(|a| a.bin))
                        .collect()
                };
                let missing = named(plan::Adapter::Missing);
                if adapters.is_empty() {
                    (" ✓ ", GREEN, "none of your agents needs one".into(), DIM)
                } else if !missing.is_empty() {
                    (
                        " ✗ ",
                        RED,
                        format!("missing {} · Enter for how", missing.join(", ")),
                        RED,
                    )
                } else {
                    let mut parts = Vec::new();
                    let installed = named(plan::Adapter::Installed);
                    if !installed.is_empty() {
                        parts.push(format!("{} installed", installed.join(", ")));
                    }
                    let downloaded: Vec<&str> = adapters
                        .iter()
                        .filter(|(_, state)| *state == plan::Adapter::Npx)
                        .filter_map(|(h, _)| h.name())
                        .collect();
                    if !downloaded.is_empty() {
                        parts.push(format!("{} download theirs", downloaded.join(", ")));
                    }
                    (" ✓ ", GREEN, parts.join(" · "), DIM)
                }
            }
            Row::Skills => {
                let skills = plan::skills(&self.facts);
                let names = |pick: fn(&crate::plugins::Skill) -> bool| -> String {
                    skills
                        .iter()
                        .filter(|s| pick(s))
                        .map(|s| s.name.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                if self.facts.plugins.is_none() {
                    (" ✗ ", RED, "otto-agents did not answer · Enter".into(), RED)
                } else if skills.iter().any(|s| s.in_the_way()) {
                    (
                        " ✗ ",
                        RED,
                        format!(
                            "{}: a file of yours has its name · Enter",
                            names(crate::plugins::Skill::in_the_way)
                        ),
                        RED,
                    )
                } else if skills.iter().all(|s| s.linked()) {
                    (" ✓ ", GREEN, format!("{} linked", names(|_| true)), DIM)
                } else {
                    (
                        " ● ",
                        YELLOW,
                        format!("Apply links {}", names(|s| !s.linked())),
                        YELLOW,
                    )
                }
            }
            Row::Profiles => {
                let profiles = plan::profiles(&self.facts, &self.choices);
                let behind: Vec<&str> = {
                    let mut v: Vec<&str> = profiles
                        .iter()
                        .filter(|r| !r.current())
                        .map(|r| guide::vendor_name(&r.vendor))
                        .collect();
                    v.dedup();
                    v
                };
                if !self.choices.otto {
                    (" ✓ ", GREEN, "none: Otto is unticked".into(), DIM)
                } else if self.choices.backend == Backend::Herdr {
                    (" ✓ ", GREEN, "none needed in herdr".into(), DIM)
                } else if profiles.is_empty() {
                    (" ✓ ", GREEN, "none needed for Claude Code".into(), DIM)
                } else if behind.is_empty() {
                    let mut v: Vec<&str> = profiles
                        .iter()
                        .map(|r| guide::vendor_name(&r.vendor))
                        .collect();
                    v.dedup();
                    (
                        " ✓ ",
                        GREEN,
                        format!("up to date for {}", v.join(", ")),
                        DIM,
                    )
                } else {
                    (
                        " ● ",
                        YELLOW,
                        format!("Apply writes the copies for {}", behind.join(", ")),
                        YELLOW,
                    )
                }
            }
            Row::StatusReport => match plan::status_report(&self.facts, &self.choices) {
                Some(report) if report.state == "current" => {
                    (" ✓ ", GREEN, "reports to herdr".into(), DIM)
                }
                Some(report) if report.state == "left alone" => (
                    " ! ",
                    YELLOW,
                    "a file of yours has its name · Enter".into(),
                    YELLOW,
                ),
                Some(report) if report.behind() => (
                    " ● ",
                    YELLOW,
                    "Apply writes OpenCode's status report".into(),
                    YELLOW,
                ),
                _ => (" ✓ ", GREEN, "written once OpenCode is set up".into(), DIM),
            },
            Row::Step(index) => {
                let step = &self.steps[index];
                let (glyph, style) = match step.state {
                    State::Done => (" ✓ ", GREEN),
                    State::Todo if step.title == plan::REWRITE => ("[x]", YELLOW),
                    State::Todo => (" ● ", YELLOW),
                    State::Blocked => (" ! ", RED),
                    State::Offered => ("[ ]", DIM),
                };
                (glyph, style, printable(&step.summary), DIM)
            }
            Row::Apply => {
                let style = if selected {
                    format!("{REVERSE}{BOLD}")
                } else {
                    BOLD.to_owned()
                };
                line.push(&style, "Apply ");
                if selected {
                    line.fill(&style);
                }
                return line.finish();
            }
        };
        line.push(&format!("{base}{mark_style}"), mark);
        line.push(base, &format!(" {title:<TITLE_WIDTH$}"));
        line.push(&format!("{base}{note_style}"), &note);
        if selected {
            line.fill(REVERSE);
        }
        line.finish()
    }

    fn results_lines(&self, cursor: usize, cols: usize, rows: usize) -> Vec<String> {
        let mut lines = vec![
            self.header(cols, Some("Results")),
            otto_term_kit::rule(cols),
            String::new(),
        ];
        for (i, outcome) in self.outcomes.iter().enumerate() {
            let selected = cursor == i;
            let base = if selected { REVERSE } else { "" };
            let mut line = Spans::new(cols);
            line.push(base, if selected { " ▸ " } else { "   " });
            let (glyph, style) = if outcome.ok {
                (" ✓ ", GREEN)
            } else {
                (" ✗ ", RED)
            };
            line.push(&format!("{base}{style}"), glyph);
            line.push(base, &format!(" {:<TITLE_WIDTH$}", outcome.title));
            let last = outcome
                .log
                .lines()
                .rev()
                .find(|l| !l.trim().is_empty())
                .unwrap_or_default();
            line.push(&format!("{base}{DIM}"), &printable(last.trim()));
            if selected {
                line.fill(REVERSE);
            }
            lines.push(line.finish());
        }
        lines.push(String::new());
        lines.push(plain(cols, &format!(" {}", self.status)));
        while lines.len() + 1 < rows {
            lines.push(String::new());
        }
        lines.push(plain_styled(
            cols,
            DIM,
            " ↑↓ move  enter/v what it printed  b back  q quit",
        ));
        lines
    }

    fn scroll_frame(
        &self,
        crumb: &str,
        content: &[String],
        scroll: usize,
        cols: usize,
        rows: usize,
    ) -> Vec<String> {
        let mut lines = vec![self.header(cols, Some(crumb)), otto_term_kit::rule(cols)];
        let page = rows.saturating_sub(3).max(1);
        for text in content.iter().skip(scroll).take(page) {
            lines.push(text_line(cols, text));
        }
        while lines.len() + 1 < rows {
            lines.push(String::new());
        }
        let first = if content.is_empty() { 0 } else { scroll + 1 };
        let last = (scroll + page).min(content.len());
        let mut help = Spans::new(cols);
        help.push(DIM, " ↑↓ scroll  space/b page  q back");
        help.push_right(DIM, &format!("lines {first}–{last} of {} ", content.len()));
        lines.push(help.finish());
        lines
    }
}

/// What the welcome says: what setup is for, what it does and leaves to
/// the user, and where the rest of the configuration lives.
const WELCOME: &str = "\
Some parts of Otto rely on programs on your system. Setup finds what
is installed, sets up what it can, and shows the commands for the
rest, such as installing a program or signing in. Nothing changes
until you press Apply.

Everything else is in Settings.";

/// What setup can set up, as a title and a line on what it is. More
/// dependencies come here as setup grows.
const TOPICS: [(&str, &str); 1] = [(
    "Otto Agents",
    "AI agents that answer in Ask and run your Sessions",
)];

/// One line of instructions, styled by what it is (see `guide.rs`): a step
/// says who does it, a command stands out to copy, a file's contents sit
/// behind a gutter.
fn text_line(cols: usize, text: &str) -> String {
    let mut line = Spans::new(cols);
    let steps = [
        ("#you ", YELLOW, "you run this"),
        ("#setup ", CYAN, "setup does this on Apply"),
        ("#done ", GREEN, "done"),
    ];
    if let Some((title, style, who)) = steps
        .iter()
        .find_map(|(tag, style, who)| Some((text.strip_prefix(tag)?, *style, *who)))
    {
        line.push(BOLD, &format!(" {title}"));
        line.push(style, &format!("  · {who}"));
    } else if let Some(heading) = text.strip_prefix("# ") {
        line.push(BOLD, &format!(" {heading}"));
    } else if let Some(command) = text.strip_prefix("$ ") {
        line.push(DIM, "   $ ");
        line.push(&format!("{BOLD}{CYAN}"), command);
    } else if let Some(contents) = text.strip_prefix("│ ") {
        line.push(DIM, "   │ ");
        line.push("", contents);
    } else {
        line.push("", &format!(" {text}"));
    }
    line.finish()
}

/// The new scroll position after `key`, or `None` to go back.
fn scrolled(key: Key, scroll: usize, page: usize, total: usize) -> Option<usize> {
    let max = total.saturating_sub(page);
    let scroll = match key {
        Key::Up | Key::Char('k') => scroll.saturating_sub(1),
        Key::Down | Key::Char('j') => scroll + 1,
        Key::PageUp | Key::Char('b') => scroll.saturating_sub(page),
        Key::PageDown | Key::Char(' ') | Key::Char('f') => scroll + page,
        Key::Home | Key::Char('g') => 0,
        Key::End | Key::Char('G') => max,
        Key::Esc | Key::Enter | Key::Char('q') | Key::Char('v') | Key::Left => return None,
        _ => scroll,
    };
    Some(scroll.min(max))
}

fn plain(cols: usize, text: &str) -> String {
    plain_styled(cols, "", text)
}

fn plain_styled(cols: usize, style: &str, text: &str) -> String {
    let mut line = Spans::new(cols);
    line.push(style, text);
    line.finish()
}
