use super::*;
use chrono::{Datelike, NaiveDate};

fn date(v: &Value, key: &str) -> Result<NaiveDate> {
    field(v, key).parse().map_err(|_| Error::InvalidTime)
}
fn months(v: &Value, key: &str) -> Option<u32> {
    v[key].as_u64().and_then(|n| u32::try_from(n).ok())
}

// Keep contradictory and expired assertions visible. Never let insertion order
// decide which party or condition has a favorable result.
fn consensus<'a>(values: impl Iterator<Item = &'a str>) -> &'a str {
    let answers: BTreeSet<_> = values
        .filter(|v| !matches!(*v, "planned" | "test_only" | "unknown"))
        .collect();
    match answers.len() {
        0 => "unknown",
        1 => answers.first().unwrap(),
        _ => "conflict",
    }
}

pub(super) struct Facts<'a> {
    day: NaiveDate,
    current: BTreeSet<(&'static str, &'a str)>,
    by_use: BTreeMap<(&'a str, &'static str), Vec<&'a Value>>,
    trials_by_option: BTreeMap<&'a str, Vec<&'a Value>>,
    reviews_by_trial: BTreeMap<&'a str, &'a Value>,
    pub sources: Vec<Value>,
}
impl<'a> Facts<'a> {
    pub fn new(v: &'a Value, as_of: &str) -> Result<Self> {
        let day = as_of
            .get(..10)
            .ok_or(Error::InvalidTime)?
            .parse()
            .map_err(|_| Error::InvalidTime)?;
        let instant = parse_as_of(as_of)?;
        let as_of = instant.as_str();
        let mut result = Self {
            day,
            current: BTreeSet::new(),
            by_use: BTreeMap::new(),
            trials_by_option: BTreeMap::new(),
            reviews_by_trial: BTreeMap::new(),
            sources: vec![],
        };
        let uses = id_map(v, "uses")?;
        let scopes = id_map(v, "scopes")?;
        let options = id_map(v, "options")?;
        let trials = id_map(v, "trials")?;

        for k in [
            "records",
            "policies",
            "timing",
            "options",
            "trials",
            "equivalences",
        ] {
            for x in rows(v, k) {
                let id = field(x, "id");

                let uid = field(x, "use");
                let u = uses.get(uid).ok_or(Error::InvalidReference)?;
                let from = parse_as_of(field(x, "asserted_at"))?;
                let until = x["valid_until"].as_str().map(parse_as_of).transpose()?;
                if until.as_ref().is_some_and(|d| *d <= from) {
                    return Err(Error::InvalidTime);
                }
                let mut state = match until {
                    _ if from.as_str() > as_of => "future",
                    None => "validity_unknown",
                    Some(t) if t.as_str() <= as_of => "expired",
                    _ => "active",
                };
                match k {
                    "policies" => {
                        check(x["role"] == u["role"])?;
                        let start = date(x, "effective")?;
                        let end = x.get("until").map(|_| date(x, "until")).transpose()?;
                        if end.is_some_and(|d| d <= start) {
                            return Err(Error::InvalidTime);
                        }
                        if day < start || end.is_some_and(|d| day >= d) {
                            state = "out_of_period";
                        }
                        if x.get("deadline").is_some() {
                            date(x, "deadline")?;
                            check(x["requirement"] == "required")?;
                        }
                    }
                    "timing" => check(x["criterion"].is_null() == x["classification"].is_null())?,
                    "options" => {
                        if let Some(peer) = x["peer_use"].as_str() {
                            let p = uses.get(peer).ok_or(Error::InvalidReference)?;
                            let scope = scopes
                                .get(field(p, "scope"))
                                .ok_or(Error::InvalidReference)?;
                            check(
                                uid != peer && p["role"] == "verify" && scope["party"] == u["peer"],
                            )?;
                        }
                        if let Some(alt) = x["alternative"].as_str() {
                            check(alt != id && options.get(alt).is_some_and(|a| a["use"] == uid))?;
                        }
                    }
                    "trials" => {
                        let scope = scopes
                            .get(field(x, "scope"))
                            .ok_or(Error::InvalidReference)?;
                        let dest = scopes
                            .get(field(u, "scope"))
                            .ok_or(Error::InvalidReference)?;
                        check(
                            scope["system"] == dest["system"]
                                && scope["party"] == dest["party"]
                                && options
                                    .get(field(x, "option"))
                                    .is_some_and(|o| o["use"] == uid),
                        )?;
                        if parse_as_of(field(x, "performed_at"))? > from {
                            return Err(Error::InvalidTime);
                        }
                    }
                    "equivalences" => {
                        let t = trials
                            .get(field(x, "trial"))
                            .ok_or(Error::InvalidReference)?;
                        check(
                            t["use"] == uid
                                && t["condition"] == x["condition"]
                                && u["scope"] == x["destination"]
                                && t["scope"] != x["destination"],
                        )?;
                        if parse_as_of(field(t, "performed_at"))? > from {
                            return Err(Error::InvalidTime);
                        }
                    }
                    _ => {}
                }
                if state == "active"
                    && matches!(k, "equivalences" | "policies" | "timing")
                    && matches!(field(x, "source"), "test" | "supplier")
                {
                    state = "unconfirmed";
                }
                if state == "active" {
                    result.current.insert((k, id));
                }
                result.sources.push(json!({"assertion":x,"id":id,"use":uid,"group":k,"status":state,"reference":x["reference"],"actor":x["actor"],"source":x["source"],"asserted_at":from,"valid_until":x["valid_until"]}));
                match k {
                    "trials" => result
                        .trials_by_option
                        .entry(field(x, "option"))
                        .or_default()
                        .push(x),
                    "equivalences" => {
                        if state == "active" {
                            result
                                .reviews_by_trial
                                .entry(field(x, "trial"))
                                .or_insert(x);
                        }
                    }
                    _ => result.by_use.entry((uid, k)).or_default().push(x),
                }
            }
        }
        Ok(result)
    }
    fn group<'b>(&'b self, id: &'b str, k: &'b str) -> &'b [&'a Value] {
        self.by_use.get(&(id, k)).map_or(&[], Vec::as_slice)
    }
    fn active(&self, group: &str, x: &Value) -> bool {
        self.current.contains(&(group, field(x, "id")))
    }

    // Independent declarations can complement one another. A conflict only
    // withholds the disputed value, never an unrelated enterprise estimate.
    fn timing(&self, id: &str) -> (Value, bool) {
        let mut merged = json!({});
        let mut conflict = false;
        let mut contributing = BTreeSet::new();
        let mut horizons = BTreeMap::new();
        for x in self
            .group(id, "timing")
            .iter()
            .copied()
            .filter(|x| self.active("timing", x))
        {
            contributing.insert(field(x, "id"));
            for key in [
                "preference",
                "enterprise_months",
                "confidentiality_months",
                "exchange",
                "criterion",
                "classification",
            ] {
                if let Some(value) = x.get(key) {
                    if let Some(old) = merged.get(key) {
                        if old != value {
                            merged[key] = Value::Null;
                            conflict = true;
                        }
                    } else {
                        merged[key] = value.clone();
                    }
                }
            }
            for h in rows(x, "horizons") {
                let entry = horizons.entry(field(h, "id")).or_insert(Some(h));
                if *entry != Some(h) {
                    *entry = None;
                    conflict = true;
                }
            }
        }
        if merged["criterion"].is_null() || merged["classification"].is_null() {
            merged["criterion"] = Value::Null;
            merged["classification"] = Value::Null;
        }
        if contributing.len() == 1 {
            merged["id"] = json!(contributing.first());
        }
        merged["horizons"] = Value::Array(horizons.into_values().flatten().cloned().collect());
        (merged, conflict)
    }

    pub fn evaluate(&self, u: &Value) -> Result<Value> {
        let id = field(u, "id");
        let mut item = u.clone();
        let records = self.group(id, "records");
        item["record_ids"] = json!(records.iter().map(|x| &x["id"]).collect::<Vec<_>>());
        let answers = |kind: &str| {
            consensus(
                records
                    .iter()
                    .filter(|x| {
                        x["kind"] == kind
                            && self.active("records", x)
                            && match field(x, "source") {
                                "operations" | "owner" | "review" => true,
                                "test" => kind == "interoperability",
                                "policy" => kind == "retention",
                                _ => false,
                            }
                    })
                    .map(|x| field(x, "value")),
            )
        };
        item["confirmation"] = json!(answers("usage"));
        let mut follow = BTreeSet::new();
        if matches!(field(&item, "confirmation"), "unknown" | "conflict") {
            follow.insert("confirm_usage");
        }
        let one = |k: &str| -> (&Value, bool) {
            let mut it = self
                .group(id, k)
                .iter()
                .copied()
                .filter(|x| self.active(k, x));
            let first = it.next().unwrap_or(&Value::Null);
            if it.next().is_some() {
                (&Value::Null, true)
            } else {
                (first, false)
            }
        };
        let (p, conflict) = one("policies");
        let (t, time_conflict) = self.timing(id);
        let t = &t;
        if conflict {
            follow.insert("resolve_policy_conflict");
        }
        if time_conflict {
            follow.insert("resolve_timing_conflict");
        }
        let exchange_missing =
            p["needs_exchange"] == true && !matches!(field(t, "exchange"), "vulnerable" | "other");
        if exchange_missing {
            follow.insert("confirm_key_establishment");
        }
        let requirement = if p.is_null() || exchange_missing {
            "unknown"
        } else {
            field(p, "requirement")
        };
        if requirement == "unknown" {
            follow.insert("check_policy_scope");
        }
        let role = field(u, "role");
        // Use the explicitly reviewed table row only for a compatible primitive.
        // Do not derive table membership or parameters from a certificate name.
        let applicable = match (role, field(p, "algorithm")) {
            ("sign", "RSA" | "RSA-PSS" | "ECDSA" | "DSA" | "Ed25519" | "Ed448")
            | ("establish", "RSA" | "DH" | "ECDH" | "X25519" | "X448") => !matches!(
                field(p, "parameters").to_ascii_lowercase().as_str(),
                "unknown" | "unspecified" | "0"
            ),
            _ => false,
        };
        let standard = match (role, field(p, "standard")) {
            ("verify_archive", _) | ("verify", _) => "check_permission",
            ("encrypt", _) | (_, "outside") => "outside_plan",
            ("sign", "table2") | ("establish", "table4") if !exchange_missing && applicable => {
                match self.day.year() {
                    ..=2030 => "before_deprecation",
                    2031..=2035 => "deprecated",
                    _ => "disallowed",
                }
            }
            _ => "unknown",
        };
        if standard == "unknown" {
            follow.insert("check_standard_scope");
        }
        let deadline = if requirement == "required" && !p["deadline"].is_null() {
            Some(date(p, "deadline")?)
        } else {
            None
        };
        let duration = months(t, "enterprise_months");
        let schedule = deadline
            .zip(duration)
            .and_then(|(d, m)| timing::schedule(self.day, d, m));
        let overdue = deadline.map(|d| self.day > d);
        if requirement == "required" {
            if deadline.is_none() {
                follow.insert("confirm_deadline");
            }
            if duration.is_none() {
                follow.insert("estimate_duration");
            }
            if duration.is_some() && deadline.is_some() && schedule.is_none() {
                follow.insert("review_calendar_boundary");
            }
        }
        let urgency = match (overdue, schedule) {
            (Some(true), _) => "past_deadline",
            (_, Some((m, _))) if m < 0 => "shortfall",
            (_, Some((0, _))) => "no_margin",
            (_, Some(_)) => "margin",
            _ => "unknown",
        };
        item["need"] = json!({"policy":p["id"],"edition":p["edition"],"clause":p["clause"],"algorithm":p["algorithm"],"parameters":p["parameters"],"standard":standard,"requirement":requirement,
   "deadline":deadline,"preference":t["preference"],"timing":t["id"],"enterprise_months":duration,"margin_months":schedule.map(|s|s.0),"latest_start":schedule.map(|s|s.1),"past_deadline":overdue,"urgency":urgency});
        if role == "establish"
            || !t["confidentiality_months"].is_null()
            || !rows(t, "horizons").is_empty()
        {
            let lifetime = months(t, "confidentiality_months");
            let criterion = lifetime.zip(t["classification"].as_str());
            let confirmed = role == "establish" && t["exchange"] == "vulnerable";
            let evaluate = |h| timing::exposure(confirmed, lifetime, criterion, duration, h);
            let scenarios=rows(t,"horizons").iter().map(|h|json!({"id":h["id"],"months":h["months"],"margin_months":evaluate(months(h,"months")).margin_months})).collect::<Vec<_>>();
            let exp = evaluate(
                rows(t, "horizons")
                    .first()
                    .and_then(|h| months(h, "months")),
            );
            if !confirmed {
                follow.insert("confirm_key_establishment");
            }
            if confirmed && duration.is_none() {
                follow.insert("estimate_duration");
            }
            if confirmed && rows(t, "horizons").is_empty() {
                follow.insert("confirm_horizon");
            }
            if confirmed && lifetime.is_some() && exp.qualitative.is_none() {
                follow.insert("confirm_criterion");
            }
            if lifetime.is_none() {
                follow.insert("confirm_confidentiality");
            }
            item["hndl"] = json!({"months":lifetime,"criterion":t["criterion"],"classification":exp.qualitative,"missing":exp.missing,"horizons":scenarios});
        }
        let mut plans = vec![];
        for opt in self.group(id, "options") {
            let mut missing = vec![];
            let mut blockers = vec![];
            let mut dependencies = vec![];
            let mut supported = vec![];
            for condition in rows(opt, "conditions") {
                if !self.active("options", opt) {
                    let mut stale = condition.clone();
                    stale["status"] = json!("unknown");
                    if matches!(field(condition, "name"), "peer" | "verifiers") {
                        dependencies.push(stale);
                    } else {
                        missing.push(stale);
                    }
                    continue;
                }
                if matches!(field(condition, "name"), "peer" | "verifiers") {
                    dependencies.push(condition.clone());
                    continue;
                }
                match field(condition, "status") {
                    "blocked" => blockers.push(condition),
                    "unknown" => missing.push(condition.clone()),
                    _ => supported.push(condition),
                }
            }
            let state = if !self.active("options", opt) {
                "unknown"
            } else if !blockers.is_empty() {
                "blocked"
            } else if !missing.is_empty() || dependencies.len() == rows(opt, "conditions").len() {
                "unknown"
            } else {
                "supported"
            };
            if state == "blocked" {
                follow.insert("review_alternative");
            }
            if state == "unknown" {
                follow.insert("check_prerequisites");
            }
            let mut tests = vec![];
            let mut passed = BTreeSet::new();
            let mut failed = BTreeSet::new();
            for trial in self
                .trials_by_option
                .get(field(opt, "id"))
                .into_iter()
                .flatten()
            {
                let review = self.reviews_by_trial.get(field(trial, "id"));
                let here = trial["scope"] == u["scope"];
                let active = self.active("trials", trial) && self.active("options", opt);
                let applied = active && trial["passed"] == true && (here || review.is_some());
                if applied {
                    passed.insert(field(trial, "condition"));
                }
                if active && trial["passed"] == false {
                    failed.insert(field(trial, "condition"));
                    follow.insert("investigate_failure");
                }
                tests.push(json!({"id":trial["id"],"scope":trial["scope"],"condition":trial["condition"],"performed_at":trial["performed_at"],"passed":trial["passed"],"applicable":applied,"review":review.map(|r|&r["id"])}));
            }
            let mut next = vec![];
            for (condition, action) in [
                ("interoperability", "test_interoperability"),
                ("load", "test_load"),
                ("rollback", "test_rollback"),
                ("future_candidate", "ask_supplier"),
            ] {
                if !passed.contains(condition) || failed.contains(condition) {
                    next.push(action);
                    follow.insert(action);
                }
            }
            plans.push(json!({"id":opt["id"],"candidate":opt["candidate"],"method":opt["method"],"state":state,"supported":supported,"missing":missing,"blockers":blockers,"dependencies":dependencies,"alternative":opt["alternative"],"peer_use":opt["peer_use"],"tests":tests,"next":next}));
        }
        item["options"] = json!(plans);
        for kind in [
            "deployment",
            "new_use",
            "old_signing_stopped",
            "interoperability",
            "key_retired",
            "rollback_prevented",
        ] {
            item["operations"][kind] = json!(answers(kind));
        }
        let reason = records
            .iter()
            .find(|x| {
                x["kind"] == "retention"
                    && self.active("records", x)
                    && matches!(
                        field(x, "source"),
                        "operations" | "owner" | "review" | "policy"
                    )
                    && x["value"] == "allowed"
                    && !x["reason"].is_null()
            })
            .map(|x| &x["reason"]);
        let retention = match (role, answers("retention"), requirement, reason) {
            ("verify_archive", "allowed", "permitted", Some(_)) => "allowed",
            ("verify_archive", "prohibited", _, _) | ("verify_archive", _, "required", _) => {
                "action_required"
            }
            ("verify_archive", _, _, _) => {
                follow.insert("review_archive_permission");
                "unknown"
            }
            _ => "not_applicable",
        };
        if answers("new_use") == "yes" && role == "sign" && answers("old_signing_stopped") != "yes"
        {
            follow.insert("confirm_signing_stop");
        }
        if answers("new_use") == "yes" {
            if answers("key_retired") != "yes" {
                follow.insert("confirm_key_retirement");
            }
            if answers("rollback_prevented") != "yes" {
                follow.insert("check_rollback_risk");
            }
        }
        item["operations"]["retention"] = json!(retention);
        item["operations"]["reason"] = json!(reason);
        item["next"] = json!(follow);
        Ok(item)
    }
}
