//! `choractl record`: frames of a headless session with a stepped clock.
//!
//! Each frame moves the scene time of the core by exactly one frame time
//! (`record.step`), hands that time to every plugin that exports
//! `clock.step`, and saves the picture of the output (`record.frame`).
//! The frames then show the same motion on a fast and on a slow
//! renderer. The methods of the core work only on the admin socket and
//! only on the headless backend. With `--hold`, the scene clock stands
//! still after the recording too, so that the next recording goes on
//! where this one stopped.

use std::path::{Path, PathBuf};

use crate::Client;
use chora_scene::ipc::{MethodCall, Picture};

use base64::{Engine, engine::general_purpose::STANDARD};
use serde::Deserialize;
use serde_json::{Value, json};

/// The method of a plugin that takes the time of a frame.
const CLOCK: &str = "clock.step";

/// What `choractl record` takes.
#[derive(clap::Args)]
pub struct Recording {
    /// Frames per second of the scene time.
    #[arg(long, default_value_t = 30)]
    fps: u32,
    /// How many frames.
    #[arg(long)]
    frames: u32,
    /// The directory of the files frame-00001.png and on.
    #[arg(long)]
    out: PathBuf,
    /// The output; the first one if not set.
    #[arg(long)]
    output: Option<String>,
    /// A file with one request per line, sent before the step of its
    /// frame: {"frame": N, "method": "input.inject", "params": {}}.
    #[arg(long)]
    script: Option<PathBuf>,
    /// How the frames show the pointer: mark (as the screen, with the
    /// mark of injected input), arrow (a plain arrow, no mark) or none.
    #[arg(long, default_value = "mark", value_parser = ["mark", "arrow", "none"])]
    pointer: String,
    /// Keep the scene clock of the core still after the recording, until
    /// `record.hold` says otherwise: the stretches of one take then follow
    /// each other, with no scene time in between (`record.hold`).
    #[arg(long)]
    hold: bool,
}

/// A request of a script, sent before the step of its frame.
#[derive(Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Cue {
    /// The frame, counted from 1.
    frame: u32,
    method: String,
    #[serde(default)]
    params: Value,
}

/// The cues of a script: one JSON object per line, sorted by frame. Empty
/// lines are skipped.
pub fn parse_script(text: &str) -> Result<Vec<Cue>, String> {
    let mut cues = Vec::new();
    for (number, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let cue: Cue =
            serde_json::from_str(line).map_err(|e| format!("script line {}: {e}", number + 1))?;
        if cue.method.starts_with("record.") {
            return Err(format!(
                "script line {}: {} belongs to the recording itself",
                number + 1,
                cue.method
            ));
        }
        cues.push(cue);
    }
    cues.sort_by_key(|c| c.frame);
    Ok(cues)
}

/// The file of a frame, counted from 1.
pub fn frame_file(out: &Path, frame: u32) -> PathBuf {
    out.join(format!("frame-{frame:05}.png"))
}

/// The clients that export `clock.step`.
fn clocks(client: &mut Client) -> Result<Vec<String>, String> {
    let methods: Value = client
        .call("methods.list", Value::Null)
        .map_err(|e| e.to_string())?;
    let names = methods.as_array().into_iter().flatten();
    Ok(names
        .filter(|m| m["name"] == CLOCK)
        .filter_map(|m| m["client"].as_str().map(String::from))
        .collect())
}

/// Steps the clocks of the plugins, and then once more those of the parts
/// that a plugin named in its answer: they draw what it told them in its
/// step. A plugin that ended meanwhile, as a script may ask, has no clock
/// to step.
fn step_clocks(
    client: &mut Client,
    clocks: &[String],
    ms: Option<f64>,
    hold: bool,
) -> Result<(), String> {
    let mut step = |name: &str| {
        let call = MethodCall {
            client: name.into(),
            method: CLOCK.into(),
            params: json!({"ms": ms, "hold": hold}),
        };
        match client.call::<_, Value>("methods.call", call) {
            Ok(answer) => Ok(answer),
            Err(_) if !self::clocks(client)?.iter().any(|clock| clock == name) => Ok(Value::Null),
            Err(err) => Err(format!("{name} {CLOCK}: {err}")),
        }
    };
    let mut told = Vec::new();
    for name in clocks {
        told.extend(parts(&step(name)?, clocks));
    }
    told.iter().try_for_each(|part| step(part).map(|_| ()))
}

/// The clocks among the parts that the answer to a step names.
fn parts(answer: &Value, clocks: &[String]) -> Vec<String> {
    let named = answer["parts"].as_array().into_iter().flatten();
    named
        .filter_map(Value::as_str)
        .filter(|part| clocks.iter().any(|clock| clock == part))
        .map(String::from)
        .collect()
}

/// One step of the scene time of the core and of the plugins.
fn step(client: &mut Client, recording: &Recording, clocks: &[String]) -> Result<(), String> {
    let step: Value = client
        .call("record.step", json!({"fps": recording.fps}))
        .map_err(|e| e.to_string())?;
    step_clocks(client, clocks, step["time_ms"].as_f64(), recording.hold)
}

/// The frames of a recording. A first step stops the clocks before the
/// first request of the script, so that what the script starts moves
/// only with the steps.
fn frames(client: &mut Client, recording: &Recording, clocks: &[String]) -> Result<(), String> {
    let script = match &recording.script {
        Some(path) => parse_script(
            &std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?,
        )?,
        None => Vec::new(),
    };
    let mut cues = script.into_iter().peekable();
    step(client, recording, clocks)?;
    for frame in 1..=recording.frames {
        while let Some(cue) = cues.next_if(|c| c.frame <= frame) {
            client
                .call::<_, Value>(&cue.method, cue.params)
                .map_err(|e| format!("frame {frame}: {}: {e}", cue.method))?;
        }
        step(client, recording, clocks)?;
        let picture: Picture = client
            .call(
                "record.frame",
                json!({"output": recording.output, "pointer": recording.pointer}),
            )
            .map_err(|e| format!("frame {frame}: {e}"))?;
        let png = STANDARD
            .decode(&picture.png)
            .map_err(|e| format!("the picture is no base64: {e}"))?;
        let file = frame_file(&recording.out, frame);
        std::fs::write(&file, png).map_err(|e| format!("{}: {e}", file.display()))?;
    }
    Ok(())
}

/// Whether the clocks of the plugins run again at the end of a recording: not with `--hold`,
/// which keeps them where they stand for the next stretch of the take.
fn lets_clocks_run(recording: &Recording) -> bool {
    !recording.hold
}

/// Records the frames, then lets the clocks of the core and of the
/// plugins run again, also after a failure.
pub fn record(client: &mut Client, recording: &Recording) -> Result<(), String> {
    std::fs::create_dir_all(&recording.out)
        .map_err(|e| format!("{}: {e}", recording.out.display()))?;
    if recording.hold {
        client
            .call::<_, Value>("record.hold", json!({"on": true}))
            .map_err(|e| e.to_string())?;
    }
    let clocks = clocks(client)?;
    let recorded = frames(client, recording, &clocks);
    let released = if lets_clocks_run(recording) {
        step_clocks(client, &clocks, None, false)
    } else {
        Ok(())
    };
    let stopped = client
        .call::<_, Value>("record.stop", Value::Null)
        .map_err(|e| e.to_string());
    recorded?;
    released?;
    stopped?;
    crate::print(&json!({
        "frames": recording.frames,
        "fps": recording.fps,
        "out": recording.out,
        "clocks": clocks,
    }));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(clap::Parser)]
    struct Wrapper {
        #[command(flatten)]
        recording: Recording,
    }

    #[test]
    fn a_recording_holds_the_clock_only_when_asked() {
        use clap::Parser;

        let held = Wrapper::try_parse_from(["r", "--frames", "3", "--out", "d", "--hold"]).unwrap();
        assert!(held.recording.hold);
        let free = Wrapper::try_parse_from(["r", "--frames", "3", "--out", "d"]).unwrap();
        assert!(!free.recording.hold);
    }

    /// The window manager xp tells its panel in its own step what shows: the
    /// panel is stepped after it, whatever the order of their names.
    #[test]
    fn the_parts_of_a_plugin_are_stepped_after_it() {
        let clocks = ["desk", "panel", "xp"].map(String::from);
        let answer = json!({"parts": ["panel", "gone"]});
        assert_eq!(parts(&answer, &clocks), ["panel"]);
        assert_eq!(parts(&Value::Null, &clocks), [""; 0]);
    }

    /// dj1-2 (take): with `--hold` the stretches of one take follow each other with no time in
    /// between, so the clocks of the plugins stand as well: an animation that a stretch left
    /// half way (a lift of 700 ms after four frames) goes on with the next stretch instead of
    /// running out on the wall clock in the second between them.
    #[test]
    fn a_held_recording_leaves_the_clocks_of_the_plugins_stopped() {
        use clap::Parser;

        let held = Wrapper::try_parse_from(["r", "--frames", "3", "--out", "d", "--hold"]).unwrap();
        assert!(!lets_clocks_run(&held.recording), "held: the clocks stand");
        let free = Wrapper::try_parse_from(["r", "--frames", "3", "--out", "d"]).unwrap();
        assert!(
            lets_clocks_run(&free.recording),
            "not held: the clocks run again"
        );
    }

    #[test]
    fn a_script_gives_its_cues_sorted_by_frame() {
        let text = "{\"frame\": 9, \"method\": \"input.inject\", \"params\": {\"events\": []}}\n\n\
                    {\"frame\": 2, \"method\": \"methods.call\"}\n";
        let cues = parse_script(text).unwrap();
        assert_eq!(cues.iter().map(|c| c.frame).collect::<Vec<_>>(), vec![2, 9]);
        assert_eq!(cues[0].params, Value::Null);
    }

    #[test]
    fn a_script_names_the_line_of_a_mistake() {
        let err = parse_script("{\"frame\": 1, \"method\": \"a.b\"}\n{\"frame\": }").unwrap_err();
        assert!(err.starts_with("script line 2"), "{err}");
        let err = parse_script("{\"frame\": 1, \"method\": \"record.stop\"}").unwrap_err();
        assert!(err.contains("record.stop"), "{err}");
    }

    #[test]
    fn frames_have_names_that_sort() {
        let file = frame_file(Path::new("/tmp/out"), 42);
        assert_eq!(file, Path::new("/tmp/out/frame-00042.png"));
    }

    /// A core with the clocks of `desk` and `xp`. That of `desk` breaks, and
    /// `panel` is gone.
    fn answer(request: &Value) -> Value {
        let name = request["params"]["client"].as_str();
        match (request["method"].as_str(), name) {
            (Some("methods.list"), _) => json!({"result": [
                {"client": "desk", "name": CLOCK}, {"client": "xp", "name": CLOCK}]}),
            (Some("methods.call"), Some("xp")) => json!({"result": {"parts": ["panel"]}}),
            (Some("methods.call"), _) => json!({"error": {"code": 1, "message": "no"}}),
            _ => json!({"result": null}),
        }
    }

    /// The tour of the construct took a desktop away while a recording ran:
    /// its panel ended, and the recording with it (12-26).
    #[test]
    fn a_plugin_that_ends_does_not_end_the_recording() {
        use std::io::{BufRead, BufReader, Write};
        let dir = chora_scene::testing::TempDir::new("choractl-record");
        let path = dir.join("core.sock");
        let listener = std::os::unix::net::UnixListener::bind(&path).unwrap();
        std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut writer = stream.try_clone().unwrap();
            for line in BufReader::new(stream).lines().map_while(Result::ok) {
                let request: Value = serde_json::from_str(&line).unwrap();
                let mut answer = answer(&request);
                answer["jsonrpc"] = json!("2.0");
                answer["id"] = request["id"].clone();
                let _ = writeln!(writer, "{answer}");
            }
        });
        let mut client = Client::connect(&path, &chora_scene::ipc::Hello::default()).unwrap();
        let steps = |names: &[&str], client: &mut Client| {
            let clocks: Vec<String> = names.iter().map(ToString::to_string).collect();
            step_clocks(client, &clocks, Some(33.0), true)
        };
        steps(&["panel", "xp"], &mut client).expect("panel is gone");
        let err = steps(&["desk"], &mut client).unwrap_err();
        assert!(err.starts_with("desk clock.step"), "{err}");
    }
}
