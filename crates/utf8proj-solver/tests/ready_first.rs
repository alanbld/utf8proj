use chrono::NaiveDate;
use utf8proj_core::{DiagnosticCode, Scheduler};
use utf8proj_parser::native::parse;
use utf8proj_solver::{
    level_resources_with_options, CpmSolver, LevelingOptions, LevelingResult, LevelingStrategy,
};

fn level(source: &str) -> LevelingResult {
    level_with_options(source, None)
}

fn level_with_options(source: &str, max_project_delay_factor: Option<f64>) -> LevelingResult {
    let source = format!(
        "project \"test\" {{ start: 2026-04-04 calendar: weekdays }}\n\
         calendar \"weekdays\" {{ working_days: mon-fri }}\n{source}"
    );
    let project = parse(&source).unwrap();
    let base = CpmSolver::with_status_date(NaiveDate::from_ymd_opt(2026, 4, 8).unwrap())
        .schedule(&project)
        .unwrap();
    level_resources_with_options(
        &project,
        &base,
        &project.calendars[0],
        &LevelingOptions {
            strategy: LevelingStrategy::ReadyFirst,
            max_project_delay_factor,
            ..LevelingOptions::default()
        },
    )
}

fn dates(result: &LevelingResult, task: &str, start: &str, finish: &str) {
    assert!(!has_constraint_error(result), "{:?}", result.diagnostics);
    let scheduled = &result.schedule().tasks[task];
    assert_eq!(
        scheduled.start,
        start.parse::<NaiveDate>().unwrap(),
        "{task} start"
    );
    assert_eq!(
        scheduled.finish,
        finish.parse::<NaiveDate>().unwrap(),
        "{task} finish"
    );
    for assignment in &scheduled.assignments {
        assert_eq!(assignment.start, scheduled.start);
        assert_eq!(assignment.finish, scheduled.finish);
    }
}

#[test]
fn uses_feasible_start_then_source_order_and_keeps_real_dependencies() {
    let result = level(
        r#"
        resource unassigned "unassigned" { capacity: 1 }
        resource alice "alice" { capacity: 1 }
        milestone gate "gate" {}
        task z_first "z_first" { duration: 2d assign: unassigned depends: gate }
        task a_waits "a_waits" { duration: 1d assign: unassigned depends: gate }
        task parallel "parallel" { duration: 3d assign: alice depends: gate }
        task after_first "after_first" { duration: 1d assign: alice depends: z_first }
        task last "last" { duration: 1d assign: unassigned depends: after_first }
    "#,
    );
    dates(&result, "z_first", "2026-04-06", "2026-04-07");
    dates(&result, "parallel", "2026-04-06", "2026-04-08");
    dates(&result, "a_waits", "2026-04-08", "2026-04-08");
    dates(&result, "after_first", "2026-04-09", "2026-04-09");
    dates(&result, "last", "2026-04-10", "2026-04-10");
}

#[test]
fn applies_working_day_dependency_anchors() {
    let result = level(
        r#"
        task prep "prep" { duration: 4d }
        milestone gate "gate" { depends: prep }
        task same_day "same_day" { duration: 0d depends: gate }
        task lead "lead" { duration: 1d depends: gate -1d }
        task start_to_start "start_to_start" { duration: 1d depends: gate SS +1d }
        task finish_to_finish "finish_to_finish" { duration: 1d depends: gate FF }
        task start_to_finish "start_to_finish" { duration: 1d depends: gate SF }
        task friday "friday" { duration: 1d depends: prep }
        milestone after_friday "after_friday" { depends: friday }
        task lagged "lagged" { duration: 1d depends: friday +1d }
        task same_finish "same_finish" { duration: 1d depends: friday FF }
        milestone at_finish_boundary "at_finish_boundary" { depends: friday FF }
    "#,
    );
    for (id, day) in [
        ("same_day", "2026-04-10"),
        ("lead", "2026-04-08"),
        ("start_to_start", "2026-04-13"),
        ("finish_to_finish", "2026-04-09"),
        ("start_to_finish", "2026-04-09"),
        ("after_friday", "2026-04-13"),
        ("lagged", "2026-04-14"),
        ("same_finish", "2026-04-10"),
        ("at_finish_boundary", "2026-04-13"),
    ] {
        dates(&result, id, day, day);
    }
}

#[test]
fn instant_project_finish_does_not_consume_a_working_day() {
    let result = level_with_options(
        r#"
        task work "work" { duration: 1d }
        milestone end "end" { depends: work }
    "#,
        Some(1.0),
    );
    dates(&result, "end", "2026-04-07", "2026-04-07");
    assert_eq!(result.schedule().project_duration.as_days(), 1.0);
    assert_eq!(result.metrics.project_duration_increase, 0);
}

#[test]
fn rejects_plans_outside_the_ready_first_scope() {
    let cases = [
        r#"task fixed "fixed" { duration: 1d must_start_on: 2026-04-06 }"#,
        r#"task started "started" { duration: 2d actual_start: 2026-04-06 complete: 10% }"#,
        r#"task summary "summary" { task leaf "leaf" { duration: 1d } }"#,
        r#"
        resource alice "Alice" { capacity: 1 }
        resource bob "Bob" { capacity: 1 }
        task pair "pair" { duration: 1d assign: alice, bob }
        "#,
        r#"
        calendar "crew" { working_days: mon, wed }
        resource dev "Dev" { capacity: 1 calendar: crew }
        task work "work" { duration: 1d assign: dev }
        "#,
        r#"
        resource dev "Dev" { capacity: 1 leave: 2026-04-06..2026-04-07 }
        task work "work" { duration: 1d assign: dev }
        "#,
    ];
    for source in cases {
        let result = level(source);
        assert!(
            has_constraint_error(&result),
            "{source}: {:?}",
            result.diagnostics
        );
        assert_eq!(
            result.schedule().project_end,
            result.original_schedule.project_end
        );
    }
}

#[test]
fn rejects_unavailable_capacity_and_project_duration_over_the_cap() {
    let unavailable = level(
        r#"
        resource dev "Dev" { capacity: 0.5 }
        task work "work" { duration: 1d assign: dev }
        "#,
    );
    assert!(has_constraint_error(&unavailable));

    let limited = level_with_options(
        r#"
        resource dev "Dev" { capacity: 1 }
        task a "a" { duration: 2d assign: dev }
        task b "b" { duration: 2d assign: dev }
        "#,
        Some(1.0),
    );
    assert!(has_constraint_error(&limited));
}

fn has_constraint_error(result: &LevelingResult) -> bool {
    result
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == DiagnosticCode::E003InfeasibleConstraint)
}
