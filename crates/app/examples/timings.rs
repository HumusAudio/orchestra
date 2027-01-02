// SPDX-License-Identifier: GPL-3.0-or-later

//! # timings — the budgets of ADR-0007 in milliseconds
//!
//! A developer tool, run by `cargo xtask timings` and never distributed (SCALETTA F2.23a, owner's choices
//! AJ1–AJ8 of 2027-01-01). The CI counts **instructions**, which do not change from run to run
//! (ADR-0016); the budgets are in **seconds**, and only a real run can tell them. It measures this
//! machine at this moment: close the other programs, plug the power in, and do not compare two
//! computers by it.
//!
//! # Two ways
//! - **Without a window** (the default): each case is prepared, run and drawn into an image in
//!   memory, several times. What is missing is only the way from the image to the screen.
//! - **`--window`**: a real window, which scrolls and zooms the normal score by itself for a few
//!   seconds and closes. It also gives the start-up time and the memory of an empty project. It needs
//!   a display, so neither CI nor the tests run it (CLAUDE.md §3).
//!
//! # What a time is
//! *Work* is the app's part: the command, the engraving, the layout, the recording. *Drawing* is the
//! pixels of the damaged area. Their sum is compared with the budget, except for a re-layout, which is
//! work alone. The median says how it usually goes, the worst what the user may notice; the verdict
//! looks at the **worst**, which is the stricter of the two.
//!
//! # Why an example
//! It needs the reference scores, which are only for tests (ADR-0031): an example may use
//! `[dev-dependencies]`, a binary of the program may not.

#![forbid(unsafe_code)]
#![expect(
    clippy::print_stdout,
    clippy::print_stderr,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a measuring tool: it reports to the terminal, and a failed setup must stop it loudly \
              instead of giving the time of something else"
)]

use std::hint::black_box;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use orchestra_app::{MainWindow, SceneContext, ZoomRequest};
use orchestra_core_model::{
    Articulation, ArticulationSet, Command, Document, DynamicLevel, DynamicMark, DynamicPlacement,
    Editor, EventChange, MarkSpec, MeterMode, ScorePoint, Spacing,
};
use orchestra_core_time::{BarIndex, Meter, MeterChange};
use orchestra_playback::{Performance, Unrolled};
use orchestra_test_scores::{Instruments, Size, plain};
use orchestra_ui::{
    CpuRenderer, Damage, DisplayList, Image, InputEvent, NamedKey, Point, Rect, Renderer,
    WheelDelta, WindowApp, WindowOptions, WindowRequest,
};

#[path = "../benches/steps/mod.rs"]
mod steps;
use steps::{WINDOW, character, named};

/// How the tool is called.
const USAGE: &str = "\
usage: cargo xtask timings [--heavy] [<case>]   without a window; only the cases whose name
                                                contains <case>, if given
       cargo xtask timings --window             in a window, which closes by itself";

/// How many times a case runs on the normal score.
const NORMAL_RUNS: usize = 15;

/// And on the heavy one, whose preparation takes seconds.
const HEAVY_RUNS: usize = 5;

/// How many steps of scrolling or zooming are measured, one after the other.
const STEPS: usize = 120;

/// A whole 1080p screen, logical pixels: the screen of the reference laptop (ADR-0007).
const SCREEN: Rect = Rect::new(0.0, 0.0, 1920.0, 1080.0);

/// How long each part of the window's run lasts.
const PART: Duration = Duration::from_secs(5);

/// Entry point: reads the options and runs one of the two ways.
fn main() -> ExitCode {
    let started = Instant::now();
    let mut window = false;
    let mut size = Size::Normal;
    let mut only = String::new();
    for argument in std::env::args().skip(1) {
        match argument.as_str() {
            "--window" => window = true,
            "--heavy" => size = Size::Heavy,
            other if !other.starts_with('-') && only.is_empty() => other.clone_into(&mut only),
            _ => {
                eprintln!("{USAGE}");
                return ExitCode::FAILURE;
            }
        }
    }
    if window {
        in_window(started)
    } else {
        headless(size, &only)
    }
}

// ---------------------------------------------------------------------------------------------
// Samples and the table
// ---------------------------------------------------------------------------------------------

/// The time of one run: the app's work and the drawing.
#[derive(Clone, Copy)]
struct Sample {
    /// The command, the engraving, the layout, the recording.
    work: Duration,
    /// The pixels.
    drawing: Duration,
}

/// What a budget of ADR-0007 is compared with.
#[derive(Clone, Copy)]
enum Limit {
    /// Work and drawing within so many milliseconds.
    Total(f64),
    /// The work alone.
    Work(f64),
    /// No budget: for information.
    None,
}

/// Milliseconds, as a number to print.
fn ms(time: Duration) -> f64 {
    time.as_secs_f64() * 1000.0
}

/// The median and the worst of `times`. O(n log n); `times` is never empty.
fn median_and_worst(times: impl Iterator<Item = Duration>) -> (f64, f64) {
    let mut times: Vec<Duration> = times.collect();
    times.sort_unstable();
    (ms(times[times.len() / 2]), ms(times[times.len() - 1]))
}

/// Prints the heading of the table.
fn heading() {
    println!(
        "{:<20}{:>5}{:>11}{:>11}{:>11}{:>11}  budget",
        "case", "runs", "work", "drawing", "total", "worst"
    );
}

/// Prints the line of `name`: medians of the three times, the worst of what has a budget.
fn report(name: &str, samples: &[Sample], limit: Limit) {
    let (work, worst_work) = median_and_worst(samples.iter().map(|s| s.work));
    let (drawing, _) = median_and_worst(samples.iter().map(|s| s.drawing));
    let (total, worst_total) = median_and_worst(samples.iter().map(|s| s.work + s.drawing));
    let (worst, verdict) = match limit {
        Limit::Total(budget) => (worst_total, judged(worst_total, budget, "")),
        Limit::Work(budget) => (worst_work, judged(worst_work, budget, " of work")),
        Limit::None => (worst_total, "-".to_owned()),
    };
    println!(
        "{name:<20}{:>5}{work:>11.2}{drawing:>11.2}{total:>11.2}{worst:>11.2}  {verdict}",
        samples.len()
    );
}

/// "≤ 50 ms: ok", or how far over the worst time is.
fn judged(worst: f64, budget: f64, of: &str) -> String {
    if worst <= budget {
        format!("<= {budget:.0} ms{of}: ok")
    } else {
        format!("<= {budget:.0} ms{of}: OVER ({:.1}x)", worst / budget)
    }
}

// ---------------------------------------------------------------------------------------------
// Without a window
// ---------------------------------------------------------------------------------------------

/// The renderer and the image it draws into: the window's own frame, without the screen.
struct Canvas {
    /// The program's renderer.
    renderer: CpuRenderer,
    /// The frame, one device pixel per logical pixel.
    image: Image,
}

impl Canvas {
    /// A canvas of the size of `bounds`.
    fn new(bounds: Rect) -> Self {
        let faces = SceneContext::new().unwrap().faces;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "the two constant sizes of this tool, whole and positive"
        )]
        let image = Image::new(bounds.width() as u32, bounds.height() as u32).unwrap();
        Self {
            renderer: CpuRenderer::new(faces),
            image,
        }
    }

    /// Draws what changed in `list` and answers how long it took.
    fn draw(&mut self, list: &mut DisplayList) -> Duration {
        let damage: Damage = list.take_damage();
        let start = Instant::now();
        self.renderer
            .render(list, &orchestra_app::theme(), &damage, 1.0, &mut self.image)
            .unwrap();
        start.elapsed()
    }
}

/// A case: its name, its budget, how to prepare it and what is measured.
struct Case {
    /// The name, the same as the benchmark's of `notation_view` where there is one.
    name: &'static str,
    /// Its budget.
    limit: Limit,
    /// The window one step before (not measured).
    setup: fn(Size) -> (MainWindow, DisplayList),
    /// The step (measured with the layout that follows it).
    step: fn(&mut MainWindow, &mut DisplayList),
}

/// Presses Enter: the answer of an open dialog.
fn enter(window: &mut MainWindow, list: &mut DisplayList) {
    window.input(&named(NamedKey::Enter), list);
}

/// The steps the user waits for: from a key to its frame, 50 ms.
const CASES: [Case; 13] = [
    Case {
        name: "arrow_step",
        limit: Limit::Total(50.0),
        setup: steps::to_step,
        step: |window, list| window.input(&steps::right(), list),
    },
    Case {
        name: "note_entry",
        limit: Limit::Total(50.0),
        setup: steps::to_entry,
        step: |window, list| window.input(&character('c'), list),
    },
    Case {
        // A note changed and its systems placed again: the "re-layout after one note".
        name: "pitch_step",
        limit: Limit::Work(16.0),
        setup: steps::to_pitched,
        step: |window, list| window.input(&steps::up(), list),
    },
    Case {
        name: "clear_range_step",
        limit: Limit::Total(50.0),
        setup: steps::to_selected_range,
        step: |window, list| window.input(&named(NamedKey::Delete), list),
    },
    Case {
        // Four chords and rests pasted over one staff: an edit of a few notes, as `pitch_step`.
        name: "paste_step",
        limit: Limit::Work(16.0),
        setup: steps::to_paste,
        step: |window, list| {
            let action = window.actions().unwrap().paste;
            window.run_action(action, list);
        },
    },
    Case {
        name: "repeat_selection_step",
        limit: Limit::Total(50.0),
        setup: steps::to_repeat_selection,
        step: |window, list| {
            let action = window.actions().unwrap().repeat_selection;
            window.run_action(action, list);
        },
    },
    Case {
        name: "insert_bar_step",
        limit: Limit::Total(50.0),
        setup: steps::to_selected_range,
        step: |window, list| {
            let action = window.actions().unwrap().insert_bar;
            window.run_action(action, list);
        },
    },
    Case {
        name: "repeat_bar_step",
        limit: Limit::Total(50.0),
        setup: steps::to_repeat_bar,
        step: |window, list| {
            let action = window.actions().unwrap().repeat_bar;
            window.run_action(action, list);
        },
    },
    Case {
        name: "meter_step",
        limit: Limit::Total(50.0),
        setup: steps::to_meter,
        step: enter,
    },
    Case {
        name: "key_step",
        limit: Limit::Total(50.0),
        setup: steps::to_key,
        step: enter,
    },
    Case {
        name: "instruments_step",
        limit: Limit::Total(50.0),
        setup: steps::to_instruments,
        step: enter,
    },
    Case {
        // No dialog changes the spacing yet: the command itself.
        name: "spacing_step",
        limit: Limit::Total(50.0),
        setup: steps::opened,
        step: |window, list| {
            let wider = Spacing::new(100, 80, 60).unwrap();
            window.execute(&Command::SetSpacing(wider), list).unwrap();
        },
    },
    Case {
        // One notch over a window of the benchmarks' size; the whole screen is `scroll`.
        name: "scroll_step",
        limit: Limit::Total(1000.0 / 30.0),
        setup: steps::opened,
        step: |window, list| window.input(&wheel(-1.0), list),
    },
];

/// A turn of the wheel by `lines`.
fn wheel(lines: f32) -> InputEvent {
    InputEvent::Wheel {
        delta: WheelDelta::Lines { x: 0.0, y: lines },
    }
}

/// Measures every case whose name contains `only` on the score of `size`.
fn headless(size: Size, only: &str) -> ExitCode {
    let (runs, score) = match size {
        Size::Normal => (NORMAL_RUNS, "normal score: 100 bars, 10 staves"),
        Size::Heavy => (HEAVY_RUNS, "heavy score: 1000 bars, 30 staves"),
    };
    println!("{score}; milliseconds, medians and the worst run\n");
    if matches!(size, Size::Heavy) {
        // Owner's choice AJ5: ADR-0007 gives its budgets for the normal score.
        println!("The budgets are for 100 bars: on this score they are targets, not limits.\n");
    }
    heading();
    let wanted = |name: &str| name.contains(only);
    if wanted("open") {
        let (load, open) = opening(size, runs);
        report("open: read", &load, Limit::None);
        report("open: show", &open, Limit::None);
        let both: Vec<Sample> = load
            .iter()
            .zip(&open)
            .map(|(a, b)| Sample {
                work: a.work + b.work,
                drawing: b.drawing,
            })
            .collect();
        report("open", &both, Limit::Total(1000.0));
    }
    for (name, zooming) in [("scroll", false), ("zoom", true)] {
        if wanted(name) {
            report(name, &moving(size, zooming), Limit::Total(1000.0 / 30.0));
        }
    }
    let mut canvas = Canvas::new(WINDOW);
    for case in CASES.iter().filter(|case| wanted(case.name)) {
        let samples: Vec<Sample> = (0..runs).map(|_| run(case, size, &mut canvas)).collect();
        report(case.name, &samples, case.limit);
    }
    model(size, runs, &wanted);
    ExitCode::SUCCESS
}

/// One run of `case`: prepared, its window drawn once (the glyphs are in the cache, as in use), then
/// the step, the layout and the drawing of what changed.
fn run(case: &Case, size: Size, canvas: &mut Canvas) -> Sample {
    let (mut window, mut list) = (case.setup)(size);
    list.damage_all();
    canvas.draw(&mut list);
    let start = Instant::now();
    (case.step)(&mut window, &mut list);
    window.layout(WINDOW, &mut list);
    let work = start.elapsed();
    assert!(!list.damage().is_empty(), "{} changed nothing", case.name);
    let drawing = canvas.draw(&mut list);
    Sample { work, drawing }
}

/// Opening a project: the file's bytes read into a document, then the window showing it. The disk is
/// left out, as in the phase benchmark: a few megabytes from an SSD take a few milliseconds.
fn opening(size: Size, runs: usize) -> (Vec<Sample>, Vec<Sample>) {
    let bytes = orchestra_io::to_bytes(&plain(size, Instruments::Plain)).unwrap();
    let mut canvas = Canvas::new(WINDOW);
    (0..runs)
        .map(|_| {
            let (mut window, mut list) = steps::empty_window();
            canvas.draw(&mut list);
            let start = Instant::now();
            let document = orchestra_io::from_bytes(black_box(&bytes)).unwrap();
            let read = start.elapsed();
            let start = Instant::now();
            window.open_document(document, &mut list);
            window.layout(WINDOW, &mut list);
            let work = start.elapsed();
            let drawing = canvas.draw(&mut list);
            let read = Sample {
                work: read,
                drawing: Duration::ZERO,
            };
            (read, Sample { work, drawing })
        })
        .unzip()
}

/// A continuous scroll (or zoom in and out) over a whole 1080p screen, one sample per frame.
fn moving(size: Size, zooming: bool) -> Vec<Sample> {
    let (mut window, mut list) = steps::opened(size);
    let mut canvas = Canvas::new(SCREEN);
    window.layout(SCREEN, &mut list);
    window.finish_view(&mut list);
    window.layout(SCREEN, &mut list);
    list.damage_all();
    canvas.draw(&mut list);
    (0..STEPS)
        .map(|step| {
            let start = Instant::now();
            move_once(&mut window, &mut list, SCREEN, step, zooming);
            let work = start.elapsed();
            // At the end of the score nothing would move, and nothing would be measured.
            assert!(!list.damage().is_empty(), "step {step} changed nothing");
            let drawing = canvas.draw(&mut list);
            Sample { work, drawing }
        })
        .collect()
}

/// Step number `step` of a scroll down the score, or of a zoom that goes four steps in and four out.
fn move_once(
    window: &mut MainWindow,
    list: &mut DisplayList,
    bounds: Rect,
    step: usize,
    zooming: bool,
) {
    if zooming {
        let steps = if (step / 4).is_multiple_of(2) { 1 } else { -1 };
        window.zoom(ZoomRequest {
            steps,
            anchor: None,
        });
        window.layout(bounds, list);
    } else {
        window.input(&wheel(-1.0), list);
    }
}

/// The cases without an interface that SCALETTA sends here: a section of the score written again in
/// another meter (ADR-0026 R11), and the played notes brought up to date after a note and after a
/// dynamic (ADR-0027 §9, 1 ms).
fn model(size: Size, runs: usize, wanted: &dyn Fn(&str) -> bool) {
    let names = ["rewrite_meter", "update_note", "update_dynamic"];
    if !names.iter().any(|name| wanted(name)) {
        return;
    }
    let ready = Editor::new(plain(size, Instruments::Plain));
    let doc = ready.document();
    let middle = doc.bars().ids()[doc.bars().len() / 2];
    let commands = [
        Command::ChangeMeter {
            bar: middle,
            change: Some(MeterChange::new(Meter::new(&[3], 4).unwrap())),
            mode: MeterMode::Rewrite,
        },
        accent(doc),
        Command::AddMark(MarkSpec::Dynamic {
            instrument: doc.tracks()[0].instrument().id(),
            at: ScorePoint::start_of(middle),
            placement: DynamicPlacement::instrument(doc.tracks()[0].instrument().staves()[0].id()),
            mark: DynamicMark::Level(DynamicLevel::Pp),
        }),
    ];
    for (i, (name, command)) in names.into_iter().zip(&commands).enumerate() {
        if !wanted(name) {
            continue;
        }
        let samples: Vec<Sample> = (0..runs)
            .map(|_| {
                let mut editor = Editor::new(doc.clone());
                let mut path = Unrolled::new(doc).unwrap();
                let mut performance = Performance::new(doc, &path).unwrap();
                let start = Instant::now();
                let changes = editor.execute(command).unwrap();
                let executed = start.elapsed();
                let start = Instant::now();
                path.update(editor.document(), &changes).unwrap();
                performance
                    .update(editor.document(), &path, &changes)
                    .unwrap();
                let updated = start.elapsed();
                Sample {
                    // The first is about the command, the others about what follows it.
                    work: if i == 0 { executed } else { updated },
                    drawing: Duration::ZERO,
                }
            })
            .collect();
        report(name, &samples, Limit::Work(if i == 0 { 16.0 } else { 1.0 }));
    }
}

/// An accent on the first chord of the first voice from the middle bar on.
fn accent(doc: &Document) -> Command {
    let voice = doc.tracks()[0].instrument().voices()[0].id();
    let middle = doc.bars().len() / 2;
    let event = (middle..doc.bars().len())
        .filter_map(|bar| doc.bars().id_at(BarIndex::new(u32::try_from(bar).ok()?)))
        .filter_map(|bar| doc.events(voice, bar).ok())
        .flat_map(|events| events.iter())
        .find(|event| event.event().chord().is_some())
        .unwrap()
        .event()
        .id();
    Command::ChangeEvent {
        event,
        change: EventChange::Articulations(ArticulationSet::EMPTY.with(Articulation::Accent)),
    }
}

// ---------------------------------------------------------------------------------------------
// In a window
// ---------------------------------------------------------------------------------------------

/// What the window does now.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    /// The empty project shows: the start-up time and the memory.
    Start,
    /// Waits for the systems out of sight, which the window places in its idle time.
    Settle,
    /// Scrolls.
    Scroll,
    /// Zooms.
    Zoom,
    /// Closes.
    End,
}

/// The program's main window, moved by itself: what the window asks of an app goes to it, and every
/// wake-up makes one more step. The next wake-up is always "now", so a frame starts as soon as the one
/// before it is on its way to the screen.
struct Driven {
    /// The main window.
    window: MainWindow,
    /// When the program started.
    started: Instant,
    /// The last bounds the window gave.
    bounds: Rect,
    /// What it does now, and since when.
    part: (Part, Instant),
    /// The steps made in this part.
    step: usize,
    /// When the last frame was seen painted.
    last: Option<Instant>,
    /// The times between two painted frames of this part.
    frames: Vec<Duration>,
}

impl Driven {
    /// Passes to `part`.
    fn begin(&mut self, part: Part) {
        self.part = (part, Instant::now());
        self.step = 0;
        self.last = None;
        self.frames.clear();
    }

    /// Prints the frames of the part that ends.
    fn tell(&self, name: &str) {
        if self.frames.is_empty() {
            println!("{name}: no frame was painted");
            return;
        }
        let (median, worst) = median_and_worst(self.frames.iter().copied());
        let mut sorted = self.frames.clone();
        sorted.sort_unstable();
        // One frame in a hundred is slower than this.
        let late = ms(sorted[sorted.len() * 99 / 100]);
        let total: Duration = self.frames.iter().sum();
        #[expect(clippy::cast_precision_loss, reason = "a few hundred frames")]
        let rate = self.frames.len() as f64 / total.as_secs_f64();
        println!(
            "{name}: {rate:.0} frames a second over {} frames; median {median:.1} ms, \
             99 in 100 within {late:.1} ms, worst {worst:.1} ms",
            self.frames.len()
        );
    }
}

impl WindowApp for Driven {
    fn layout(&mut self, bounds: Rect, list: &mut DisplayList) {
        self.bounds = bounds;
        self.window.layout(bounds, list);
    }

    /// The user's events are left out: a pointer crossing the window would change what is measured.
    fn input(&mut self, _event: &InputEvent, _list: &mut DisplayList) {}

    fn advance(&mut self, now: Instant, list: &mut DisplayList) {
        // Damage still waiting: the frame asked for is not painted yet, so there is nothing to time
        // and no step to make.
        if !list.damage().is_empty() {
            return;
        }
        let (part, since) = self.part;
        match part {
            Part::Start => {
                println!(
                    "start: {:.0} ms from the program's first line to the first frame",
                    ms(self.started.elapsed())
                );
                match resident_megabytes() {
                    Some(size) => println!("memory with an empty project: {size} MB"),
                    None => println!("memory with an empty project: not read on this system"),
                }
                self.window
                    .open_document(plain(Size::Normal, Instruments::Plain), list);
                self.window.layout(self.bounds, list);
                self.begin(Part::Settle);
            }
            Part::Settle => {
                self.window.finish_view(list);
                self.window.layout(self.bounds, list);
                // The wheel scrolls what is under the pointer.
                let position = Point::new(self.bounds.width() / 2.0, self.bounds.height() / 2.0);
                self.window
                    .input(&InputEvent::PointerMoved { position }, list);
                println!(
                    "window: {} x {} logical pixels",
                    self.bounds.width(),
                    self.bounds.height()
                );
                list.damage_all();
                self.begin(Part::Scroll);
            }
            Part::Scroll | Part::Zoom => {
                if let Some(last) = self.last.replace(now) {
                    self.frames.push(now - last);
                }
                if since.elapsed() < PART {
                    let zooming = part == Part::Zoom;
                    // Down for a while and up again, so that the end of the score is never reached.
                    if zooming || (self.step / 40).is_multiple_of(2) {
                        move_once(&mut self.window, list, self.bounds, self.step, zooming);
                    } else {
                        self.window.input(&wheel(1.0), list);
                    }
                    self.step += 1;
                } else if part == Part::Scroll {
                    self.tell("scroll");
                    self.begin(Part::Zoom);
                } else {
                    self.tell("zoom");
                    self.begin(Part::End);
                    // The window asks for requests after its own events: one more frame is one.
                    list.damage_all();
                }
            }
            Part::End => {}
        }
    }

    fn next_wakeup(&self) -> Option<Instant> {
        Some(Instant::now())
    }

    fn take_window_request(&mut self) -> Option<WindowRequest> {
        // Asked again until `None`, so the answer is given once.
        (self.part.0 == Part::End && std::mem::take(&mut self.step) == 0 && self.last.is_none())
            .then(|| {
                self.last = Some(Instant::now());
                WindowRequest::Close
            })
    }
}

/// The memory the program holds now, in megabytes, read from Linux's `/proc`; `None` elsewhere.
fn resident_megabytes() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|line| line.starts_with("VmRSS:"))?;
    let kilobytes: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kilobytes / 1024)
}

/// Opens the window and lets it run.
fn in_window(started: Instant) -> ExitCode {
    let context = SceneContext::new().unwrap();
    let pair = *orchestra_ui::BuiltInTheme::Studio.pair();
    let window = MainWindow::new(
        &context.faces,
        &orchestra_app::theme(),
        &context.app_name,
        &context.window_texts,
    );
    let mut app = Driven {
        window,
        started,
        bounds: SCREEN,
        part: (Part::Start, started),
        step: 0,
        last: None,
        frames: Vec::new(),
    };
    let options = WindowOptions {
        title: context.app_name,
        pair,
        mode: orchestra_ui::ThemeMode::Dark,
        paper: orchestra_ui::ScorePaper::default(),
        width: SCREEN.width(),
        height: SCREEN.height(),
        faces: context.faces,
        decorations: orchestra_ui::decorations(),
    };
    match orchestra_ui::run(&mut app, options) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("timings: {error}");
            ExitCode::FAILURE
        }
    }
}
