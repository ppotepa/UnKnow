//! Optional demo boundary validation. Ordinary and passive chronicles never
//! opt in, and an intentionally unfinished demo need not contain a result.
use chronicle::{Event, Fault, Kind};
use kernel::GameTime;

#[derive(Default)]
pub(super) struct Bowl {
    declared: bool,
    clock: Option<(u64, u64, u64)>, // days, bell, dawn
    open: usize,
    bells: usize,
    dawns: usize,
    results: usize,
    dinner: Option<Outcome>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Outcome {
    route: u8,
    place: Option<u32>,
}

fn status(text: &str, expected_phase: &str) -> Option<Outcome> {
    let (mut phase, mut route, mut place, mut worker) = (None, None, None, None);
    for token in text.split_whitespace().skip(1) {
        let (key, value) = token.split_once(':')?;
        let slot = match key {
            "phase" => &mut phase, "outcome" => &mut route,
            "place" => &mut place, "worker" => &mut worker,
            _ => return None,
        };
        if slot.replace(value).is_some() { return None; }
    }
    if phase? != expected_phase || !matches!(worker?, "returned" | "away" | "unknown") { return None; }
    let route = route?;
    let route = ["Bread", "Sponsor", "Rent", "Promise", "Missed", "Bench"].iter().position(|&candidate| candidate == route)? as u8;
    let place = match place? {
        "-" => None,
        value if !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit()) => Some(value.parse().ok()?),
        _ => return None,
    };
    Some(Outcome { route, place })
}

impl Bowl {
    pub fn push(&mut self, e: &Event, line: usize) -> Vec<Fault> {
        let mut faults = Vec::new();
        let mut fault = |message: &str| faults.push(Fault { line, message: message.to_string() });
        if e.kind == Kind::Run {
            let mut modes = e.text.split_whitespace().filter_map(|word| word.strip_prefix("demo:"));
            if let Some(mode) = modes.next() {
                self.declared = true;
                let days = match mode { "1" => Some(1), "7" => Some(7), _ => None };
                self.clock = days.filter(|_| modes.next().is_none()).and_then(|days| {
                    let final_day = e.at.day().checked_add(days - 1)?;
                    let bell = final_day.checked_mul(GameTime::DAY)?.checked_add(20 * GameTime::HOUR)?;
                    let dawn = final_day.checked_add(1)?.checked_mul(GameTime::DAY)?.checked_add(7 * GameTime::HOUR)?;
                    Some((days, bell, dawn))
                });
                if self.clock.is_none() { fault("unsupported or overflowing demo mode: expected demo:1 or demo:7"); }
            }
            return faults;
        }
        if !self.declared { return faults; }
        let marker = e.text.split_whitespace().next().unwrap_or("");
        if !matches!(marker, "BOWL_OPEN" | "BOWL_BELL" | "BOWL_DAWN" | "BOWL_RESULT") { return faults; }
        if e.kind != Kind::Op { fault("demo boundary must be an OP record"); }
        let Some((days, bell, dawn)) = self.clock else { return faults };
        match marker {
            "BOWL_OPEN" => {
                self.open += 1;
                if self.open != 1 || self.bells != 0 { fault("demo may open only once before its bell"); }
                if e.text != format!("BOWL_OPEN days:{days} bell:{bell}") { fault("BOWL_OPEN clock differs from RUN demo mode"); }
            }
            "BOWL_BELL" => {
                self.bells += 1;
                if self.bells != 1 || self.dawns != 0 || self.results != 0 { fault("demo must have one BOWL_BELL before dawn and result"); }
                if e.at.0 != bell { fault("BOWL_BELL must occur at 20:00 on the last demo evening"); }
                self.dinner = status(&e.text, "Dinner");
                if self.dinner.is_none() { fault("invalid BOWL_BELL phase, outcome, place or worker"); }
            }
            "BOWL_DAWN" => {
                self.dawns += 1;
                if self.bells != 1 || self.dawns != 1 || self.results != 0 { fault("BOWL_DAWN requires exactly one preceding BOWL_BELL"); }
                if e.text != "BOWL_DAWN" { fault("unexpected BOWL_DAWN fields"); }
                if e.at.0 != dawn { fault("BOWL_DAWN must occur at 07:00 after the last demo evening"); }
            }
            "BOWL_RESULT" => {
                self.results += 1;
                if self.results != 1 || self.bells != 1 || self.dawns != 1 { fault("BOWL_RESULT requires one BOWL_BELL then one BOWL_DAWN and occurs only once"); }
                if e.at.0 != dawn { fault("BOWL_RESULT must finish at the demo dawn"); }
                let result = status(&e.text, "Finished");
                if result.is_none() { fault("invalid BOWL_RESULT phase, outcome, place or worker"); }
                if result.is_some() && result != self.dinner { fault("BOWL_RESULT outcome and place must agree with BOWL_BELL"); }
            }
            _ => unreachable!(),
        }
        faults
    }
}

#[cfg(test)]
mod tests {
    fn events(days: u64) -> Vec<String> {
        let last = 60 + days - 1;
        let bell = last * kernel::GameTime::DAY + 20 * kernel::GameTime::HOUR;
        vec![
            format!("d60 06:00 - RUN seed:1 size:44 people:16 demo:{days}"),
            format!("d60 12:00 p0 OP BOWL_OPEN days:{days} bell:{bell} because:#0"),
            format!("d{last} 20:00 p0 OP BOWL_BELL phase:Dinner outcome:Sponsor place:7 worker:returned because:#1"),
            format!("d{} 07:00 p0 OP BOWL_DAWN because:#2", last + 1),
            format!("d{} 07:00 p0 OP BOWL_RESULT phase:Finished outcome:Sponsor place:7 worker:returned because:#3", last + 1),
        ]
    }

    fn log(events: &[String]) -> String {
        let mut text = String::new();
        for (i, event) in events.iter().enumerate() { text.push_str(&format!("#{i} {event}\n")); }
        let last: Vec<_> = events.last().unwrap().split_whitespace().take(2).collect();
        text.push_str(&format!("#{} {} {} - END hash:0123456789abcdef events:{}\n", events.len(), last[0], last[1], events.len() + 1));
        text
    }

    #[test]
    fn both_demo_lengths_all_routes_and_partial_sessions_complete() {
        for days in [1, 7] {
            let original = events(days);
            for count in 1..=original.len() {
                let out = crate::run("complete", &log(&original[..count]), &[]).unwrap();
                assert_eq!(out.code, 0, "days:{days} prefix:{count}: {}", out.text);
            }
            for route in ["Bread", "Sponsor", "Rent", "Promise", "Missed", "Bench"] {
                for worker in ["returned", "away", "unknown"] {
                    let rows: Vec<_> = original.iter().map(|line| line.replace("outcome:Sponsor", &format!("outcome:{route}")).replace("worker:returned", &format!("worker:{worker}"))).collect();
                    assert_eq!(crate::run("complete", &log(&rows), &[]).unwrap().code, 0);
                }
            }
        }
    }

    #[test]
    fn finished_demo_rejects_mismatched_status_wrong_clock_and_malformed_fields() {
        let original = events(1);
        for (index, from, to) in [
            (2, "20:00", "19:59:59"), (3, "07:00", "06:59:59"),
            (4, "07:00", "07:00:01"), (2, "phase:Dinner", "phase:Finished"),
            (4, "phase:Finished", "phase:Morning"), (4, "outcome:Sponsor", "outcome:Bread"),
            (4, "place:7", "place:8"), (4, "outcome:Sponsor", "outcome:Pending"),
            (2, "worker:returned", "worker:missing"), (4, "place:7", "place:-1"),
            (4, "place:7", "place:4294967296"), (4, "place:7", "place:7 place:7"),
            (4, "worker:returned", ""), (3, "BOWL_DAWN", "BOWL_DAWN extra:field"),
            (1, "days:1", "days:7"), (0, "demo:1", "demo:2"),
            (0, "demo:1", "demo:1 demo:7"), (4, " OP ", " WORLD "),
        ] {
            let mut rows = original.clone();
            rows[index] = rows[index].replace(from, to);
            let text = log(&rows);
            let out = crate::run("complete", &text, &[]).unwrap();
            assert_ne!(out.code, 0, "accepted replacement {from} -> {to}");
            assert_eq!(crate::run("check", &text, &[]).unwrap().code, 0, "live checking remains structural");
        }
        let mut wrong_week = events(7);
        wrong_week[2] = wrong_week[2].replace("d66", "d60");
        assert_ne!(crate::run("complete", &log(&wrong_week), &[]).unwrap().code, 0);
    }

    #[test]
    fn result_requires_each_boundary_once_and_in_order() {
        for missing in [2, 3] {
            let mut rows = events(1);
            // Replace instead of removing so causes and IDs stay structurally valid.
            rows[missing] = rows[missing].replace(if missing == 2 { "BOWL_BELL" } else { "BOWL_DAWN" }, "UNRELATED");
            assert_ne!(crate::run("complete", &log(&rows), &[]).unwrap().code, 0);
        }
        for duplicate in [1, 2, 3, 4] {
            let mut rows = events(1);
            rows.insert(duplicate + 1, rows[duplicate].clone());
            assert_ne!(crate::run("complete", &log(&rows), &[]).unwrap().code, 0);
        }
    }

    #[test]
    fn unrelated_legacy_records_do_not_opt_into_demo_validation() {
        let mut rows = events(1);
        rows[0] = rows[0].replace(" demo:1", "");
        rows[2] = rows[2].replace("phase:Dinner", "phase:Unspecified");
        rows[4] = rows[4].replace("outcome:Sponsor", "outcome:future-format");
        assert_eq!(crate::run("complete", &log(&rows), &[]).unwrap().code, 0);
    }
}
