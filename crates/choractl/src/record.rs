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

use std::io::Write;
use std::path::{Path, PathBuf};

use base64::{Engine, engine::general_purpose::STANDARD};
use chora_scene::ipc::{MethodCall, Picture, Query};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::Client;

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
    /// A selector whose nodes are read after each frame (more than one
    /// may be given): what the frame shows, as the scene holds it.
    #[arg(long, requires = "trace")]
    watch: Vec<String>,
    /// The file of the `--watch` readings, one JSON object per frame:
    /// {"frame": N, "nodes": [{"id", "visible", "opacity", "rects"}]}.
    #[arg(long, requires = "watch")]
    trace: Option<PathBuf>,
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

/// The line of the trace of one frame: the nodes of the watched selectors, each with what a
/// frame shows of it (the id, whether it shows, its opacity, its rects per output).
pub fn trace_line(frame: u32, found: &[Value]) -> Value {
    let nodes: Vec<Value> = found
        .iter()
        .map(|n| {
            json!({
                "id": n["id"],
                "visible": n.get("visible").cloned().unwrap_or(Value::Bool(true)),
                "opacity": n.get("opacity").cloned().unwrap_or(json!(1.0)),
                "rects": n.get("rects").cloned().unwrap_or(Value::Null),
            })
        })
        .collect();
    json!({"frame": frame, "nodes": nodes})
}

/// The nodes that the watched selectors match now, once each. `id:PREFIX*` is no selector of the
/// scene (it takes ids whole): it matches the nodes whose id starts with PREFIX.
fn watched(client: &mut Client, selectors: &[String]) -> Result<Vec<Value>, String> {
    let mut found: Vec<Value> = Vec::new();
    let mut every: Option<Vec<Value>> = None;
    for selector in selectors {
        let prefix = selector
            .strip_prefix("id:")
            .and_then(|p| p.strip_suffix('*'));
        let nodes: Vec<Value> = match prefix {
            Some(prefix) => {
                if every.is_none() {
                    every = Some(
                        client
                            .call("scene.query", Query::new("*"))
                            .map_err(|e| format!("scene.query *: {e}"))?,
                    );
                }
                every
                    .iter()
                    .flatten()
                    .filter(|n| n["id"].as_str().is_some_and(|id| id.starts_with(prefix)))
                    .cloned()
                    .collect()
            }
            None => client
                .call("scene.query", Query::new(selector.clone()))
                .map_err(|e| format!("scene.query {selector}: {e}"))?,
        };
        for node in nodes {
            if !found.iter().any(|f| f["id"] == node["id"]) {
                found.push(node);
            }
        }
    }
    Ok(found)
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

fn step_clocks(client: &mut Client, clocks: &[String], ms: Option<f64>) -> Result<(), String> {
    for name in clocks {
        let call = MethodCall {
            client: name.clone(),
            method: CLOCK.into(),
            params: json!({"ms": ms}),
        };
        client
            .call::<_, Value>("methods.call", call)
            .map_err(|e| format!("{name} {CLOCK}: {e}"))?;
    }
    Ok(())
}

/// One step of the scene time of the core and of the plugins.
fn step(client: &mut Client, fps: u32, clocks: &[String]) -> Result<(), String> {
    let step: Value = client
        .call("record.step", json!({"fps": fps}))
        .map_err(|e| e.to_string())?;
    step_clocks(client, clocks, step["time_ms"].as_f64())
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
    let mut trace = match &recording.trace {
        Some(path) => Some(std::io::BufWriter::new(
            std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?,
        )),
        None => None,
    };
    step(client, recording.fps, clocks)?;
    for frame in 1..=recording.frames {
        while let Some(cue) = cues.next_if(|c| c.frame <= frame) {
            client
                .call::<_, Value>(&cue.method, cue.params)
                .map_err(|e| format!("frame {frame}: {}: {e}", cue.method))?;
        }
        step(client, recording.fps, clocks)?;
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
        if let Some(out) = trace.as_mut() {
            let line = trace_line(frame, &watched(client, &recording.watch)?);
            writeln!(out, "{line}").map_err(|e| format!("trace: {e}"))?;
        }
    }
    if let Some(out) = trace.as_mut() {
        out.flush().map_err(|e| format!("trace: {e}"))?;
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
        step_clocks(client, &clocks, None)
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
    fn a_trace_line_keeps_what_a_frame_shows_of_a_node() {
        let node = json!({"id": "construct-pane-3", "kind": "surface", "visible": true, "opacity": 0.5, "rects": {"HEADLESS-1": [1.0, 2.0, 30.0, 40.0]}});
        let line = trace_line(7, &[node]);
        assert_eq!(line["frame"], 7);
        assert_eq!(line["nodes"][0]["id"], "construct-pane-3");
        assert_eq!(line["nodes"][0]["opacity"], 0.5);
        assert_eq!(line["nodes"][0]["rects"]["HEADLESS-1"][2], 30.0);
        assert!(line["nodes"][0].get("kind").is_none());
    }

    #[test]
    fn a_trace_needs_a_watch_and_a_watch_a_trace() {
        use clap::Parser;

        let both = Wrapper::try_parse_from([
            "r", "--frames", "3", "--out", "d", "--watch", "id:a*", "--trace", "t",
        ])
        .unwrap();
        assert_eq!(both.recording.watch, vec!["id:a*".to_string()]);
        assert!(
            Wrapper::try_parse_from(["r", "--frames", "3", "--out", "d", "--watch", "id:a*"])
                .is_err()
        );
        assert!(
            Wrapper::try_parse_from(["r", "--frames", "3", "--out", "d", "--trace", "t"]).is_err()
        );
    }

    #[test]
    fn frames_have_names_that_sort() {
        let file = frame_file(Path::new("/tmp/out"), 42);
        assert_eq!(file, Path::new("/tmp/out/frame-00042.png"));
    }
}
