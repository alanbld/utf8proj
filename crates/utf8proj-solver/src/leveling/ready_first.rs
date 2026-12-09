//! Ready-first leveling for flat, unstarted work on the project calendar.

use super::{
    build_resource_timelines, build_successor_map, calculate_peak_utilization,
    compute_earliest_start, inclusive_finish, occupies_finish, project_duration_days,
    LevelingOptions, LevelingResult, ResourceTimeline,
};
use std::collections::{HashMap, HashSet};
use utf8proj_core::{
    Calendar, Diagnostic, DiagnosticCode, Duration, Project, Schedule, TaskStatus,
};

fn schedule_ready(
    project: &Project,
    base: &Schedule,
    calendar: &Calendar,
    options: &LevelingOptions,
) -> Result<Schedule, String> {
    if let Some(resource) = project
        .resources
        .iter()
        .find(|resource| !resource.capacity.is_finite() || resource.capacity < 0.0)
    {
        return Err(format!("resource '{}' has invalid capacity", resource.id));
    }
    if project
        .resources
        .iter()
        .any(|resource| resource.calendar.is_some() || resource.attributes.contains_key("leave"))
    {
        return Err("only the shared project calendar is supported".into());
    }
    for task in &project.tasks {
        let scheduled = &base.tasks[&task.id];
        if !task.children.is_empty()
            || !task.constraints.is_empty()
            || task.actual_start.is_some()
            || task.actual_finish.is_some()
            || task.explicit_remaining.is_some()
            || task.complete.unwrap_or_default() > 0.0
            || matches!(
                scheduled.status,
                TaskStatus::InProgress | TaskStatus::Complete
            )
            || scheduled.remaining_duration.minutes > scheduled.duration.minutes
            || task.regime.is_some()
            || scheduled.assignments.len() > 1
            || scheduled.assignments.iter().any(|assignment| {
                assignment.is_abstract || !assignment.units.is_finite() || assignment.units < 0.0
            })
        {
            return Err(format!(
                "task '{}' is outside the flat, unstarted, single-resource scope",
                task.id
            ));
        }
    }

    let successors = build_successor_map(project);
    let mut resources = build_resource_timelines(project, &HashMap::new());
    let open_calendar = ResourceTimeline::new(String::new(), 1.0);
    let mut schedule = base.clone();
    let mut placed = HashSet::new();
    for _ in &project.tasks {
        let mut best = None;
        for task in &project.tasks {
            if placed.contains(task.id.as_str())
                || task
                    .depends
                    .iter()
                    .any(|dep| !placed.contains(dep.predecessor.as_str()))
            {
                continue;
            }
            let scheduled = &schedule.tasks[&task.id];
            let days = scheduled.duration.as_days() as i64;
            let earliest = if task.depends.is_empty() {
                project.start
            } else {
                compute_earliest_start(&task.id, &schedule.tasks, &successors, calendar)
                    .ok_or_else(|| format!("no dependency date for '{}'", task.id))?
                    .max(project.start)
            };
            let start = match scheduled
                .assignments
                .first()
                .filter(|a| days > 0 && a.units > 0.0)
            {
                Some(assignment) => resources.get(&assignment.resource_id).and_then(|timeline| {
                    timeline.find_available_slot(days, assignment.units, earliest, calendar)
                }),
                None if days == 0 && !task.effective_regime().uses_working_days() => Some(earliest),
                None => open_calendar.find_available_slot(days.max(1), 0.0, earliest, calendar),
            }
            .ok_or_else(|| format!("no feasible slot for '{}'", task.id))?;
            // The first task in plan order wins equal starts.
            if best.map_or(true, |(best_start, _, _)| start < best_start) {
                best = Some((start, &task.id, days));
            }
        }

        let (start, id, days) = best.ok_or("no dependency-ready task remains")?;
        let finish = inclusive_finish(start, days, calendar);
        let task = schedule.tasks.get_mut(id).unwrap();
        task.start = start;
        task.finish = finish;
        task.forecast_start = start;
        task.forecast_finish = finish;
        task.start_variance_days = (start - task.baseline_start).num_days();
        task.finish_variance_days = (finish - task.baseline_finish).num_days();
        for assignment in &mut task.assignments {
            assignment.start = start;
            assignment.finish = finish;
            if days > 0 && assignment.units > 0.0 {
                resources
                    .get_mut(&assignment.resource_id)
                    .unwrap()
                    .add_usage(id, start, finish, assignment.units);
            }
        }
        placed.insert(id.as_str());
    }

    schedule.project_end = schedule
        .tasks
        .values()
        .map(|task| task.finish)
        .max()
        .unwrap_or(project.start);
    schedule.project_forecast_finish = schedule.project_end;
    schedule.project_variance_days =
        (schedule.project_forecast_finish - schedule.project_baseline_finish).num_days();
    let occupied = schedule
        .tasks
        .values()
        .any(|task| task.finish == schedule.project_end && occupies_finish(task));
    let days = project_duration_days(project.start, schedule.project_end, occupied, calendar);
    if options.max_project_delay_factor.map_or(false, |factor| {
        days as f64 > base.project_duration.as_days() * factor
    }) {
        return Err("the schedule exceeds the maximum delay factor".into());
    }
    schedule.project_duration = Duration::days(days);
    Ok(schedule)
}

pub(super) fn level(
    project: &Project,
    base: &Schedule,
    calendar: &Calendar,
    options: &LevelingOptions,
) -> LevelingResult {
    let peak = calculate_peak_utilization(project, &base.tasks);
    let mut result = LevelingResult::unchanged(base, peak, vec![]);
    let schedule = match schedule_ready(project, base, calendar, options) {
        Ok(schedule) => schedule,
        Err(message) => {
            result.diagnostics.push(Diagnostic::new(
                DiagnosticCode::E003InfeasibleConstraint,
                format!("Ready-first leveling failed: {message}"),
            ));
            return result;
        }
    };
    result.new_project_end = schedule.project_end;
    result.project_extended = schedule.project_end > base.project_end;
    result.metrics.project_duration_increase =
        (schedule.project_duration.as_days() - base.project_duration.as_days()).max(0.0) as i64;
    if result.metrics.project_duration_increase > 0 {
        let days = result.metrics.project_duration_increase;
        result.diagnostics.push(Diagnostic::new(
            DiagnosticCode::L003DurationIncreased,
            format!("Project duration increased by {days} day(s) due to ready-first leveling"),
        ));
    }
    result.metrics.peak_utilization_after = calculate_peak_utilization(project, &schedule.tasks);
    for task in schedule.tasks.values() {
        let delay = (task.start - base.tasks[&task.task_id].start).num_days();
        if delay > 0 {
            result.metrics.tasks_delayed += 1;
            result.metrics.total_delay_days += delay;
        }
    }
    result.leveled_schedule = schedule;
    result
}
