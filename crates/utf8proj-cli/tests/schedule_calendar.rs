use std::io::Write;
use std::process::Command;

use serde_json::Value;

#[test]
fn scheduling_modes_follow_the_effective_project_calendar() {
    let cases = [
        (
            r#"project "Default days" { start: 2026-04-06 }"#,
            "2026-04-07",
            "2026-04-08",
        ),
        (
            r#"
project "Named calendar" { start: 2026-04-06 calendar: chosen }
calendar "fallback" { working_days: mon-fri }
calendar "chosen" { working_days: mon, wed, fri }
"#,
            "2026-04-08",
            "2026-04-10",
        ),
    ];
    let tasks = r#"
resource dev "Developer" { capacity: 1 }
task first "First" { duration: 1d assign: dev }
task second "Second" { duration: 1d assign: dev }
task finish "Finish" { duration: 1d depends: first, second }
"#;

    for (project, second_day, third_day) in cases {
        let mut plan = tempfile::Builder::new().suffix(".proj").tempfile().unwrap();
        write!(plan, "{project}\n{tasks}").unwrap();

        for strategy in [
            None,
            Some("critical-path-first"),
            Some("hybrid"),
            Some("ready-first"),
        ] {
            let mut command = Command::new(env!("CARGO_BIN_EXE_utf8proj"));
            command
                .arg("schedule")
                .arg(plan.path())
                .args(["--format", "json"]);
            if let Some(strategy) = strategy {
                command.args(["--leveling", "--leveling-strategy", strategy]);
            }
            let output = command.output().unwrap();
            assert!(
                output.status.success(),
                "{project} {strategy:?}: {}",
                String::from_utf8_lossy(&output.stderr)
            );

            let data: Value = serde_json::from_slice(&output.stdout).unwrap();
            let tasks = data["schedule"]["tasks"].as_array().unwrap();
            let task_start = |id| {
                tasks.iter().find(|task| task["id"] == id).unwrap()["start"]
                    .as_str()
                    .unwrap()
            };
            let mut competing_starts = [task_start("first"), task_start("second")];
            competing_starts.sort_unstable();
            let (second_start, finish_start) = if strategy.is_some() {
                (second_day, third_day)
            } else {
                ("2026-04-06", second_day)
            };
            assert_eq!(competing_starts, ["2026-04-06", second_start]);
            assert_eq!(task_start("finish"), finish_start);
        }
    }
}

#[test]
fn strict_calendar_check_accepts_resource_using_the_fallback_project_calendar() {
    let mut plan = tempfile::Builder::new().suffix(".proj").tempfile().unwrap();
    write!(
        plan,
        r#"
project "Fallback calendar" {{ start: 2026-04-06 }}
calendar "crew" {{ working_days: mon, wed, fri }}
resource dev "Developer" {{ capacity: 1 calendar: crew }}
task work "Work" {{ duration: 1d assign: dev }}
"#
    )
    .unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_utf8proj"))
        .arg("check")
        .arg(plan.path())
        .args(["--strict", "--calendars", "-f", "json"])
        .output()
        .unwrap();

    let data: Value = serde_json::from_slice(&output.stdout)
        .unwrap_or_else(|error| panic!("{error}: {}", String::from_utf8_lossy(&output.stderr)));
    assert!(output.status.success(), "{data}");
    assert_eq!(data["diagnostics"], serde_json::json!([]));
}
