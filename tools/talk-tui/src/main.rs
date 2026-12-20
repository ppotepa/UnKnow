mod app;
mod composer;
mod config;
mod engine;
mod popup;
mod protocol;
mod settings;
mod ui;
mod why_view;

use std::collections::VecDeque;
use std::env;
use std::io::{self, stdout};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use ratatui::crossterm::cursor::MoveTo;
use ratatui::crossterm::event::{self, DisableBracketedPaste, EnableBracketedPaste, Event as TermEvent};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{Clear, ClearType};
use ratatui::widgets::{Paragraph, Widget};
use ratatui::{DefaultTerminal, TerminalOptions, Viewport};

use app::{error_line, Action, App, Ask, Entry};
use config::Config;
use engine::{Engine, FakeEngine, Job, ProcessEngine, Worker};

/// The settings file, in the current directory.
const CONFIG_FILE: &str = "talk.conf";

/// How long the loop waits for a key before it draws again (the spinner turns on each wait).
const POLL: Duration = Duration::from_millis(100);

const USAGE: &str = "usage: uknown-talk [--fake] [--engine PATH] [--scene FILE]
  --fake         the fake engine, without the game
  --engine PATH  the program uknown-headless (else UKNOWN_HEADLESS, else beside this program)
  --scene FILE   the scene the engine starts from
  --help         this text";

#[derive(Debug, Default, PartialEq, Eq)]
struct Options {
    help: bool,
    fake: bool,
    engine: Option<String>,
    scene: Option<String>,
}

fn parse_options(args: &[String]) -> Result<Options, String> {
    let mut options = Options::default();
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--help" | "-h" => options.help = true,
            "--fake" => options.fake = true,
            "--engine" => options.engine = Some(value_of(&mut rest, "--engine")?),
            "--scene" => options.scene = Some(value_of(&mut rest, "--scene")?),
            other => return Err(format!("unknown argument {other}")),
        }
    }
    Ok(options)
}

fn value_of(rest: &mut std::slice::Iter<String>, flag: &str) -> Result<String, String> {
    rest.next()
        .cloned()
        .ok_or_else(|| format!("{flag} needs a value"))
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let options = match parse_options(&args) {
        Ok(options) => options,
        Err(msg) => {
            eprintln!("{msg}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    if options.help {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let engine = match open_engine(&options) {
        Ok(engine) => engine,
        Err((msg, code)) => {
            eprintln!("{msg}");
            return ExitCode::from(code);
        }
    };
    match run(engine, &options) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("{err}");
            ExitCode::FAILURE
        }
    }
}

fn open_engine(options: &Options) -> Result<Box<dyn Engine + Send>, (String, u8)> {
    if options.fake {
        Ok(Box::new(FakeEngine::new()))
    } else {
        real_engine(options)
    }
}

/// The real engine: the program found by `engine_path`, started with `chat --serve`.
/// The error carries the exit code.
fn real_engine(options: &Options) -> Result<Box<dyn Engine + Send>, (String, u8)> {
    let environment = env::var("UKNOWN_HEADLESS")
        .ok()
        .filter(|value| !value.is_empty());
    let sibling = sibling_program();
    let program = engine::engine_path(
        options.engine.as_deref(),
        environment.as_deref(),
        &sibling,
        |path| path.is_file(),
    )
    .map_err(|msg| (msg, 2))?;
    let scene = options.scene.as_deref().map(Path::new);
    let engine = ProcessEngine::start(&program, scene)
        .map_err(|err| (format!("could not start {}: {err}", program.display()), 1))?;
    Ok(Box::new(engine))
}

fn sibling_program() -> PathBuf {
    let name = format!("uknown-headless{}", env::consts::EXE_SUFFIX);
    env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join(&name)))
        .unwrap_or_else(|| PathBuf::from(name))
}

/// Runs the screen; the terminal is left in its place on every exit, also on error.
fn run(engine: Box<dyn Engine + Send>, options: &Options) -> io::Result<()> {
    let mut terminal = start()?;
    let result = session(&mut terminal, engine, options);
    let left = leave(&mut terminal);
    result.and(left)
}

/// Starts the inline viewport at the bottom of the terminal, with bracketed paste on.
fn start() -> io::Result<DefaultTerminal> {
    let options = TerminalOptions {
        viewport: Viewport::Inline(ui::HEIGHT),
    };
    let terminal = ratatui::try_init_with_options(options)?;
    if let Err(err) = execute!(stdout(), EnableBracketedPaste) {
        ratatui::restore();
        return Err(err);
    }
    Ok(terminal)
}

fn leave(terminal: &mut DefaultTerminal) -> io::Result<()> {
    let paste = execute!(stdout(), DisableBracketedPaste);
    let cleared = terminal.clear();
    ratatui::restore();
    paste.and(cleared)
}

/// The engine's worker and the requests it has not answered yet, in the order sent.
struct Link<'a> {
    worker: Worker,
    pending: VecDeque<Ask>,
    options: &'a Options,
}

/// Queues a request. A stopped engine gives an error line instead.
fn request(link: &mut Link<'_>, queue: &mut VecDeque<Action>, ask: Ask, job: Job) {
    match link.worker.ask(job) {
        Ok(()) => link.pending.push_back(ask),
        Err(msg) => queue.push_back(error_line(msg)),
    }
}

fn request_startup(link: &mut Link<'_>, queue: &mut VecDeque<Action>) {
    request(link, queue, Ask::Hello, Job::Hello);
    request(link, queue, Ask::Commands, Job::Send("/help".to_string()));
}

fn session(
    terminal: &mut DefaultTerminal,
    engine: Box<dyn Engine + Send>,
    options: &Options,
) -> io::Result<()> {
    let mut app = App::new();
    app.config = Config::load(Path::new(CONFIG_FILE));
    let mut link = Link {
        worker: Worker::start(engine),
        pending: VecDeque::new(),
        options,
    };
    let mut startup = VecDeque::new();
    request_startup(&mut link, &mut startup);
    perform(terminal, &mut link, &mut app, startup.into())?;

    loop {
        if drain(terminal, &mut link, &mut app)? {
            return Ok(());
        }
        app.busy = !link.pending.is_empty();
        terminal.draw(|frame| ui::draw(frame, &app))?;
        if event::poll(POLL)? {
            let actions = match event::read()? {
                TermEvent::Key(key) => app.on_key(key),
                TermEvent::Paste(text) => app.on_paste(&text),
                _ => Vec::new(),
            };
            if perform(terminal, &mut link, &mut app, actions)? {
                return Ok(());
            }
        } else {
            app.tick = app.tick.wrapping_add(1);
        }
    }
}

/// Takes the answers that have come, in order. Returns true when the screen should quit.
fn drain(terminal: &mut DefaultTerminal, link: &mut Link<'_>, app: &mut App) -> io::Result<bool> {
    while let Some(answer) = link.worker.try_answer() {
        let ask = link.pending.pop_front().unwrap_or(Ask::Line);
        let actions = app.on_answer(ask, answer);
        if perform(terminal, link, app, actions)? {
            return Ok(true);
        }
    }
    if link.worker.stopped() {
        link.pending.clear();
    }
    Ok(false)
}

/// Carries out the actions, and the requests they start. Returns true when the screen should quit.
fn perform(
    terminal: &mut DefaultTerminal,
    link: &mut Link<'_>,
    app: &mut App,
    actions: Vec<Action>,
) -> io::Result<bool> {
    let mut queue: VecDeque<Action> = actions.into();
    while let Some(action) = queue.pop_front() {
        match action {
            Action::Print(entry) => print_entry(terminal, &entry, app.config.colours)?,
            Action::Send(line) => request(link, &mut queue, Ask::Line, Job::Send(line)),
            Action::Choices(name) => {
                let line = format!("/choices {name}");
                request(link, &mut queue, Ask::Choices(name), Job::Send(line));
            }
            Action::Settings => request(
                link,
                &mut queue,
                Ask::Settings,
                Job::Send("/settings".to_string()),
            ),
            Action::Help => request(link, &mut queue, Ask::Help, Job::Send("/help".to_string())),
            Action::Why => request(link, &mut queue, Ask::Why, Job::Send("/why".to_string())),
            Action::SaveConfig(config) => {
                if let Err(err) = config.save(Path::new(CONFIG_FILE)) {
                    queue.push_back(error_line(format!("could not save {CONFIG_FILE}: {err}")));
                }
            }
            Action::Clear => reset(terminal)?,
            Action::Restart => match open_engine(link.options) {
                Ok(engine) => {
                    link.worker = Worker::start(engine);
                    link.pending.clear();
                    let config = app.config.clone();
                    *app = App::new();
                    app.config = config;
                    request_startup(link, &mut queue);
                }
                Err((message, _)) => queue.push_back(error_line(message)),
            },
            Action::Quit => return Ok(true),
        }
    }
    Ok(false)
}

/// Writes one entry into the terminal's scrollback, above the viewport.
fn print_entry(terminal: &mut DefaultTerminal, entry: &Entry, colours: bool) -> io::Result<()> {
    let width = terminal.size()?.width;
    let lines = ui::entry_lines(entry, width, colours);
    let height = lines.len() as u16;
    terminal.insert_before(height, |buf| Paragraph::new(lines).render(buf.area, buf))
}

/// Clears the screen and the scrollback, then starts the terminal again.
fn reset(terminal: &mut DefaultTerminal) -> io::Result<()> {
    execute!(
        stdout(),
        Clear(ClearType::All),
        Clear(ClearType::Purge),
        MoveTo(0, 0)
    )?;
    ratatui::restore();
    *terminal = start()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn no_arguments_means_the_real_engine() {
        assert_eq!(parse_options(&[]), Ok(Options::default()));
    }

    #[test]
    fn the_options_are_read_with_their_values() {
        let options = parse_options(&args(&[
            "--engine",
            "X:/h.exe",
            "--scene",
            "town.scene",
            "--fake",
        ]));
        assert_eq!(
            options,
            Ok(Options {
                help: false,
                fake: true,
                engine: Some("X:/h.exe".to_string()),
                scene: Some("town.scene".to_string()),
            })
        );
    }

    #[test]
    fn a_flag_without_its_value_and_an_unknown_flag_are_errors() {
        assert_eq!(
            parse_options(&args(&["--engine"])),
            Err("--engine needs a value".to_string())
        );
        assert_eq!(
            parse_options(&args(&["--nonsense"])),
            Err("unknown argument --nonsense".to_string())
        );
    }

    #[test]
    fn help_is_a_flag() {
        assert!(parse_options(&args(&["--help"])).unwrap().help);
    }
}
