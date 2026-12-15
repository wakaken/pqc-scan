use super::{
    decisions::{Assessment, Declarations, Role, ScopeId, Trial, TrialId, UseId},
    input::{check, field, id_map, rows},
    parse_as_of, Error, Result,
};
use chrono::NaiveDate;
use serde_json::{json, Value};
use std::collections::BTreeMap;

fn date(v: &Value, key: &str) -> Result<NaiveDate> {
    field(v, key).parse().map_err(|_| Error::InvalidTime)
}
use serde::Deserialize;
fn decode<'a, T: Deserialize<'a>>(v: &'a Value) -> Result<T> {
    T::deserialize(v).map_err(|_| Error::InvalidReference)
}
type Index<'a> = BTreeMap<&'a str, &'a Value>;
struct References<'a> {
    uses: Index<'a>,
    scopes: Index<'a>,
    options: Index<'a>,
    trials: Index<'a>,
}
fn references(v: &Value) -> Result<References<'_>> {
    Ok(References {
        uses: id_map(v, "uses")?,
        scopes: id_map(v, "scopes")?,
        options: id_map(v, "options")?,
        trials: id_map(v, "trials")?,
    })
}
impl References<'_> {
    fn register<'a>(
        &self,
        facts: &mut Facts<'a>,
        k: &'static str,
        x: &'a Value,
        as_of: &str,
    ) -> Result<()> {
        let uid = field(x, "use");
        let u = self.uses.get(uid).ok_or(Error::InvalidReference)?;
        let from = parse_as_of(field(x, "asserted_at"))?;
        let mut state = validity(x, &from, as_of)?;
        if k == "policies" {
            check(x["role"] == u["role"])?;
            state = policy_period(x, facts.day, state)?;
        } else {
            validate(self, k, x, u, &from)?;
        }
        facts.index(k, x, uid, state.for_source(k, field(x, "source")), &from)
    }
    fn option(&self, x: &Value, u: &Value) -> Result<()> {
        let uid = field(x, "use");
        let id = field(x, "id");
        self.peer(x, u)?;
        if let Some(alt) = x["alternative"].as_str() {
            check(alt != id && self.options.get(alt).is_some_and(|a| a["use"] == uid))?;
        }
        Ok(())
    }
    fn peer(&self, x: &Value, u: &Value) -> Result<()> {
        let uid = field(x, "use");
        if let Some(peer) = x["peer_use"].as_str() {
            let p = self.uses.get(peer).ok_or(Error::InvalidReference)?;
            let scope = self
                .scopes
                .get(field(p, "scope"))
                .ok_or(Error::InvalidReference)?;
            check(uid != peer && p["role"] == "verify" && scope["party"] == u["peer"])?;
        }
        Ok(())
    }
    fn trial(&self, x: &Value, u: &Value, from: &str) -> Result<()> {
        let uid = field(x, "use");
        let scope = self
            .scopes
            .get(field(x, "scope"))
            .ok_or(Error::InvalidReference)?;
        let dest = self
            .scopes
            .get(field(u, "scope"))
            .ok_or(Error::InvalidReference)?;
        check(
            scope["system"] == dest["system"]
                && scope["party"] == dest["party"]
                && self
                    .options
                    .get(field(x, "option"))
                    .is_some_and(|o| o["use"] == uid),
        )?;
        if parse_as_of(field(x, "performed_at"))?.as_str() > from {
            return Err(Error::InvalidTime);
        }

        Ok(())
    }
}
fn validate(refs: &References<'_>, k: &str, x: &Value, u: &Value, from: &str) -> Result<()> {
    match k {
        "timing" => check(x["criterion"].is_null() == x["classification"].is_null()),
        "options" => refs.option(x, u),
        "trials" => refs.trial(x, u, from),
        "equivalences" => equivalence(&refs.trials, x, u, from),
        _ => Ok(()),
    }
}
fn equivalence(trials: &Index<'_>, x: &Value, u: &Value, from: &str) -> Result<()> {
    let uid = field(x, "use");
    let t = trials
        .get(field(x, "trial"))
        .ok_or(Error::InvalidReference)?;
    check(
        t["use"] == uid
            && t["condition"] == x["condition"]
            && u["scope"] == x["destination"]
            && t["scope"] != x["destination"],
    )?;
    if parse_as_of(field(t, "performed_at"))?.as_str() > from {
        return Err(Error::InvalidTime);
    }

    Ok(())
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
enum AssertionStatus {
    Active,
    Future,
    Expired,
    ValidityUnknown,
    OutOfPeriod,
    Unconfirmed,
}

impl AssertionStatus {
    fn for_source(self, group: &str, source: &str) -> Self {
        match (self, group, source) {
            (Self::Active, "equivalences" | "policies" | "timing", "test" | "supplier") => {
                Self::Unconfirmed
            }
            _ => self,
        }
    }
}

fn validity(x: &Value, from: &str, as_of: &str) -> Result<AssertionStatus> {
    let until = x["valid_until"].as_str().map(parse_as_of).transpose()?;
    if until.as_ref().is_some_and(|d| d.as_str() <= from) {
        return Err(Error::InvalidTime);
    }
    Ok(match until {
        _ if from > as_of => AssertionStatus::Future,
        None => AssertionStatus::ValidityUnknown,
        Some(t) if t.as_str() <= as_of => AssertionStatus::Expired,
        _ => AssertionStatus::Active,
    })
}
fn optional_date(x: &Value, key: &str) -> Result<Option<NaiveDate>> {
    x.get(key).map(|_| date(x, key)).transpose()
}

fn policy_period(x: &Value, day: NaiveDate, state: AssertionStatus) -> Result<AssertionStatus> {
    let start = date(x, "effective")?;
    let end = optional_date(x, "until")?;
    if end.is_some_and(|d| d <= start) {
        return Err(Error::InvalidTime);
    }
    let in_period = end.map_or(day >= start, |end| (start..end).contains(&day));
    let deadline = optional_date(x, "deadline")?;
    check(deadline.is_none_or(|_| x["requirement"] == "required"))?;
    Ok(if in_period {
        state
    } else {
        AssertionStatus::OutOfPeriod
    })
}

pub(super) struct Facts<'a> {
    day: NaiveDate,
    by_use: BTreeMap<UseId<'a>, Declarations<'a>>,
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
            by_use: BTreeMap::new(),
            sources: vec![],
        };
        let refs = references(v)?;
        for k in [
            "records",
            "policies",
            "timing",
            "options",
            "trials",
            "equivalences",
        ] {
            for x in rows(v, k) {
                refs.register(&mut result, k, x, as_of)?;
            }
        }
        Ok(result)
    }

    fn index(
        &mut self,
        k: &'static str,
        x: &'a Value,
        uid: &'a str,
        state: AssertionStatus,
        from: &str,
    ) -> Result<()> {
        let id = field(x, "id");
        self.sources.push(json!({
            "assertion":x,"id":id,"use":uid,"group":k,"status":state,
            "reference":x["reference"],"actor":x["actor"],"source":x["source"],
            "asserted_at":from,"valid_until":x["valid_until"]
        }));
        let set = self.by_use.entry(UseId(uid)).or_default();
        let active = state == AssertionStatus::Active;
        match k {
            "records" => decode(x).map(|record| set.records.record(active, record)),
            "options" => decode(x).map(|change| set.options.push((active, change))),
            "trials" => decode::<Trial<'_>>(x)
                .map(|t| set.trials.entry(t.option).or_default().push((active, t))),
            _ if active => accept_review(set, k, x),
            _ => Ok(()),
        }
    }
    pub fn evaluate(&self, usage: &'a Value) -> Result<Assessment<'a>> {
        let role: Role = decode(&usage["role"])?;
        let scope = ScopeId(field(usage, "scope"));
        Ok(self
            .by_use
            .get(&UseId(field(usage, "id")))
            .unwrap_or(&Declarations::default())
            .evaluate(role, scope, self.day))
    }
}
// Only current, authoritative reviews supply estimates or permissions.
fn accept_review<'a>(set: &mut Declarations<'a>, group: &str, x: &'a Value) -> Result<()> {
    match group {
        "policies" => set.policies.push(decode(x)?),
        "timing" => set.estimates.push(decode(x)?),
        "equivalences" => {
            set.reviews
                .entry(TrialId(field(x, "trial")))
                .or_insert(field(x, "id"));
        }
        _ => return Err(Error::InvalidReference),
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expired_blockers_and_external_dependencies_stay_distinct() {
        use super::super::decisions::{Condition, Prerequisites, Status};
        let input = json!([{"name":"peer","status":"blocked","contact":"a"},{"name":"library","status":"blocked","contact":"b"}]);
        let option: Vec<Condition<'_>> = decode(&input).unwrap();
        let mut actions = std::collections::BTreeSet::new();
        let active = Prerequisites::classify(&option, true);
        assert!(matches!(active.state(&mut actions), Status::Blocked));
        assert_eq!(active.blockers.len(), 1);
        assert_eq!(active.dependencies[0].status, Status::Blocked);
        let stale = Prerequisites::classify(&option, false);
        assert!(matches!(stale.state(&mut actions), Status::Unknown));
        assert!(stale.blockers.is_empty());
        assert_eq!(stale.dependencies[0].status, Status::Unknown);
        assert_eq!(stale.missing[0].status, Status::Unknown);
    }
    #[test]
    fn policy_period_and_freshness_precede_source_authority() {
        let mut data = json!({"uses":[{"id":"u","role":"sign"}],"policies":[{
            "id":"p","use":"u","role":"sign","source":"supplier",
            "asserted_at":"2029-01-01T00:00:00Z","valid_until":"2030-01-01T00:00:00Z",
            "effective":"2029-01-01","until":"2031-01-01","requirement":"required"
        }]});
        for (at, status) in [
            ("2028-12-31T23:59:59Z", "out_of_period"),
            ("2029-01-01T01:00:00+02:00", "future"),
            ("2029-12-31T23:59:59Z", "unconfirmed"),
            ("2030-01-01T00:00:00Z", "expired"),
            ("2031-01-01T00:00:00Z", "out_of_period"),
        ] {
            let facts = Facts::new(&data, at).unwrap();
            assert_eq!(facts.sources[0]["status"], status);
            assert!(facts.by_use[&UseId("u")].policies.is_empty());
        }
        data["policies"][0]["valid_until"] = Value::Null;
        let facts = Facts::new(&data, "2029-06-01T00:00:00Z").unwrap();
        assert_eq!(facts.sources[0]["status"], "validity_unknown");
        data["policies"][0]["valid_until"] = "2029-01-01T00:00:00Z".into();
        assert!(matches!(
            Facts::new(&data, "2029-06-01T00:00:00Z"),
            Err(Error::InvalidTime)
        ));
    }
    #[test]
    fn trial_or_supplier_policy_cannot_impose_a_deadline() {
        for (source, status, requirement) in [
            ("test", "unconfirmed", "unknown"),
            ("supplier", "unconfirmed", "unknown"),
            ("policy", "active", "required"),
        ] {
            let data = json!({"uses":[{"id":"u","role":"sign"}],"policies":[{
                "id":"p","use":"u","role":"sign","source":source,
                "asserted_at":"2029-01-01T00:00:00Z","valid_until":"2032-01-01T00:00:00Z",
                "effective":"2029-01-01","deadline":"2031-01-01","requirement":"required",
                "algorithm":"RSA","parameters":"2048","standard":"table2"
            }]});
            let facts = Facts::new(&data, "2030-01-01T00:00:00Z").unwrap();
            assert_eq!(facts.sources[0]["status"], status);
            let result = json!(facts.evaluate(&data["uses"][0]).unwrap());
            assert_eq!(result["need"]["requirement"], requirement);
            assert_eq!(
                result["need"]["deadline"].is_null(),
                status == "unconfirmed"
            );
        }
    }
    #[test]
    fn missing_exchange_cannot_supply_a_deadline() {
        let p = json!({"role":"establish","standard":"table4","algorithm":"ECDH","parameters":"P-256","requirement":"required","needs_exchange":true,"deadline":"2030-01-01","effective":"2029-01-01","until":"2031-01-01"});
        let day = NaiveDate::from_ymd_opt(2029, 1, 1).unwrap();
        let end = NaiveDate::from_ymd_opt(2031, 1, 1).unwrap();
        assert_eq!(
            policy_period(&p, day, AssertionStatus::Active).unwrap(),
            AssertionStatus::Active
        );
        assert_eq!(
            policy_period(&p, end, AssertionStatus::Active).unwrap(),
            AssertionStatus::OutOfPeriod
        );
        let mut input = json!({"uses":[{"id":"u","role":"establish"}],"policies":[p],"timing":[]});
        for (role, known, expected) in [
            ("establish", false, "unknown"),
            ("establish", true, "before_deprecation"),
            ("verify", false, "check_permission"),
        ] {
            input["uses"][0]["role"] = json!(role);
            input["policies"][0]["role"] = json!(role);
            input["timing"] = if known {
                json!([{"id":"t","exchange":"other"}])
            } else {
                json!([])
            };
            for group in ["policies", "timing"] {
                for x in input[group].as_array_mut().unwrap() {
                    x["use"] = json!("u");
                    x["source"] = json!("owner");
                    x["asserted_at"] = json!("2028-01-01T00:00:00Z");
                    x["valid_until"] = json!("2032-01-01T00:00:00Z");
                }
            }
            let facts = Facts::new(&input, "2029-01-01T00:00:00Z").unwrap();
            let item = json!(facts.evaluate(&input["uses"][0]).unwrap());
            assert_eq!(item["need"]["standard"], expected);
            assert_eq!(item["need"]["deadline"].is_null(), !known);
            // An "other" exchange satisfies the policy prerequisite, but
            // does not establish a vulnerable exchange for HNDL.
            assert!(item["next"]
                .as_array()
                .unwrap()
                .contains(&json!("confirm_key_establishment")));
        }
    }
}
#[cfg(test)]
mod contract {
    use super::*;
    #[test]
    fn independent_fields_survive_irreversible_disagreement() {
        let mut data = json!({"uses":[{"id":"u","role":"establish","scope":"s"}],
            "timing":[
                {"id":"a","exchange":"vulnerable","enterprise_months":0,"confidentiality_months":12,"horizons":[{"id":"h","months":24}]},
                {"id":"b","confidentiality_months":24,"horizons":[{"id":"h","months":30},{"id":"z","months":0}]},
                {"id":"c","confidentiality_months":12,"horizons":[{"id":"h","months":24}]}],
            "policies":[{"id":"p","deadline":"2031-01-31"},{"id":"q"},{"id":"r","deadline":"2031-01-31"}],
            "records":[{"id":"x","kind":"usage","value":"active"},{"id":"y","kind":"usage","value":"unused"},{"id":"z","kind":"usage","value":"active"}]});
        for group in ["timing", "records", "policies"] {
            for row in data[group].as_array_mut().unwrap() {
                row["use"] = "u".into();
                row["source"] = "owner".into();
                row["asserted_at"] = "2028-01-01T00:00:00Z".into();
                row["valid_until"] = "2032-01-01T00:00:00Z".into();
                if group == "policies" {
                    row["role"] = "establish".into();
                    row["effective"] = "2028-01-01".into();
                    row["requirement"] = "required".into();
                    row["algorithm"] = "ECDH".into();
                    row["parameters"] = "P-256".into();
                    row["standard"] = "table4".into();
                }
            }
        }
        let facts = Facts::new(&data, "2030-01-31T00:00:00Z").unwrap();
        let item = json!(facts.evaluate(&data["uses"][0]).unwrap());
        assert_eq!(item["confirmation"], "conflict");
        assert_eq!(item["need"]["enterprise_months"], 0);
        assert_eq!(item["need"]["requirement"], "required");
        assert_eq!(item["need"]["deadline"], Value::Null);
        assert_eq!(item["hndl"]["missing"], json!(["lifetime"]));
        assert_eq!(
            item["hndl"]["horizons"],
            json!([{"id":"z","months":0,"margin_months":null}])
        );
        assert_eq!(
            item["next"],
            json!([
                "confirm_confidentiality",
                "confirm_deadline",
                "confirm_usage",
                "resolve_policy_conflict",
                "resolve_timing_conflict"
            ])
        );
    }
}
