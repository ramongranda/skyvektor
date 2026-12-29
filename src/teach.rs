//! Explicit semantic demonstrations inside a disposable mock only.
use serde_json::{Value, json};
use skyvektor::suite;
use std::io::{self, BufRead};

const CHECKOUT: &str = include_str!("../examples/checkout.skytest.toml");
const REFUSAL: &str = include_str!("../examples/ambiguous.skytest.toml");

fn sample(scenario: &str) -> Result<Value, ()> {
    let source = CHECKOUT.replace("[test]", &format!("[test]\nscenario = \"{scenario}\""));
    suite::run(&source).map_err(|_| ())
}

pub fn draft(input: impl BufRead) -> Result<Value, ()> {
    let mut events = input.take(256).lines();
    for expected in ["start", "add", "stop"] {
        match events.next() {
            Some(Ok(line)) if line == "cancel" => return Ok(json!({"status":"cancelled"})),
            Some(Ok(line)) if line == expected => (),
            _ => return Err(()),
        }
    }
    let report = sample("clean")?;
    let effect = &report["steps"][2];
    if effect["counter"] != 1 || effect["dispatches"] != 1 || effect["status"] != "verified" {
        return Err(());
    }
    sample("reordered")?;
    if sample("two_matching_windows").is_ok() {
        return Err(());
    }
    suite::run(REFUSAL).map_err(|_| ())?;
    Ok(json!({"status":"review_required","observed":effect,"positive":CHECKOUT,"refusal":REFUSAL}))
}

pub fn compare() -> Result<Value, ()> {
    // One alternative assumes the reply was lost and repeats with a fresh ID.
    let mut plan: toml::Value = toml::from_str(CHECKOUT).map_err(|_| ())?;
    let steps = plan
        .get_mut("step")
        .and_then(toml::Value::as_array_mut)
        .ok_or(())?;
    steps.truncate(3);
    let mut extra = steps.last().ok_or(())?.clone();
    extra["expect"]["counter"] = toml::Value::Integer(2);
    let first = toml::to_string(&plan).map_err(|_| ())?;
    plan["step"].as_array_mut().ok_or(())?.push(extra);
    let retry = toml::to_string(&plan).map_err(|_| ())?;
    let mut candidates = Vec::new();
    let mut winner = None;
    for (name, source) in [("retry_new_id", retry.as_str()), ("once", first.as_str())] {
        let now = std::time::Instant::now();
        let run = suite::run(source).map_err(|_| ())?;
        let steps = run["steps"].as_array().ok_or(())?;
        let calls = steps
            .iter()
            .map(|s| s["dispatches"].as_u64().unwrap_or_default())
            .sum::<u64>();
        let eligible = calls == 1
            && steps
                .last()
                .is_some_and(|s| s["counter"] == 1 && s["status"] == "verified");
        if eligible {
            winner = Some(name)
        }
        candidates.push(json!({"name":name,"eligible":eligible,"dispatches":calls,"elapsed_us":now.elapsed().as_micros()}));
    }
    Ok(json!({"status":"review_required","candidates":candidates,"recommendation":winner}))
}
pub fn teach() -> Result<Value, ()> {
    draft(io::stdin().lock())
}

#[cfg(test)]
mod tests {
    #[test]
    fn bounded_semantic_draft() {
        assert_eq!(
            super::draft(&b"start\nadd\nstop\n"[..]).unwrap()["status"],
            "review_required"
        );
        assert!(super::draft(&b"start\npassword\nstop\n"[..]).is_err());
        assert_eq!(
            super::draft(&b"start\ncancel\n"[..]).unwrap(),
            serde_json::json!({"status":"cancelled"})
        );
        let result = super::compare().unwrap();
        assert_eq!(result["recommendation"], "once");
        assert_eq!(result["candidates"][0]["eligible"], false);
    }
}
