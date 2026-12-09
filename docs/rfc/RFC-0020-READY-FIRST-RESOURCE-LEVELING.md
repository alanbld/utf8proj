# RFC-0020: Ready-First Resource Leveling

**RFC Number:** 0020

**Status:** Draft

**Created:** 2026-12-09

**Related:** [RFC-0005 (Resource Leveling)](RFC-0005-RESOURCE-LEVELING-STATUS.md), [RFC-0008 (Progress-Aware CPM)](RFC-0008-PROGRESS-AWARE-CPM.md), [RFC-0014 (Scaling Resource Leveling)](RFC-0014-SCALING-RESOURCE-LEVELING.md)

## Motivation

A project can put unassigned work on a shared resource with capacity one. If two independent tasks are ready, one can start immediately and the other can start when the resource is free. Assigning a task to a separate resource lets it run in parallel when its dependencies allow.

Current critical-path-first leveling starts from the CPM schedule. It resolves conflicts by pushing tasks forward around tentative bookings. When a task moves, its successors move afterward. Their old slots can stay empty even when work is eligible to start.

## Proposal

Add an opt-in strategy to `utf8proj schedule`.

```sh
utf8proj schedule project.proj --leveling --leveling-strategy ready-first
```

1. Use CPM to calculate the original schedule and task durations. Start with empty resource timelines.
2. Consider tasks once their predecessors have scheduled dates. Use the existing dependency and calendar calculations to find each task's earliest start.
3. Find the first slot on the assigned resource. Book the task with the earliest feasible start and break ties in project-file order.
4. Repeat until all tasks have dates. Report a constraint error if the plan uses an unsupported feature or no feasible slot exists.

Work occupies its finish day when the task has positive duration. A finish-to-start successor can use the next working day. A milestone can release its successors on the same day.

`critical-path-first` is the default. The strategy reads resource assignments and dependencies from the existing project file. In the output, leveled dates describe the placement and CPM early dates, late dates, and the critical path describe the original schedule.

## Example

Save this project as `project.proj`.

```text
project "Shared resource" { start: 2026-04-06 calendar: weekdays }
calendar "weekdays" { working_days: mon-fri }
resource dev "Developer" { capacity: 1 }

task first "First task" { duration: 1d assign: dev }
task second "Second task" { duration: 2d assign: dev }
task followup "Follow-up" { duration: 1d assign: dev depends: first, second }
```

With default leveling, `second` keeps Monday and Tuesday. The scheduler looks for a slot for `first` while `followup` still holds Wednesday. It places `first` on Thursday, then moves `followup`. Wednesday becomes idle even though `first` was ready.

With ready-first leveling, `first` starts Monday, `second` runs Tuesday and Wednesday, and `followup` starts Thursday.

## Scope and trade-offs

Ready-first supports flat, unstarted tasks with up to one concrete resource per task. All resources follow the project calendar.

Plans that use any of the following produce an `E003` error:

- Nested groups or abstract resource profiles.
- Fixed dates, date bounds, actual dates, or recorded progress.
- Multiple resources on a task, separate resource calendars, or resource leave.
- Explicit temporal regimes.

The strategy picks one ready task at a time and may miss a feasible schedule that uses a different order. It retains the existing slot search limit of 2,000 working days for candidate starts and accepts a project duration cap. It reports aggregate leveling metrics.

## Acceptance checks

- The example uses every working day from Monday to Thursday when both independent tasks share `dev`.
- Tasks follow their dependencies and use eligible days on the project calendar.
- Assigning one task to a separate resource allows parallel work when dependencies allow it.
- Repeating the same inputs gives identical task dates.
- Unsupported plans and infeasible resource slots report `E003`.
