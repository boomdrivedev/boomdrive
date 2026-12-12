//! The facts the runner reads from Flume's answers, each guarded: a field
//! absent, or of another type than Flume 0.4.1 prints it, reads as none,
//! so that no answer is misread as another. The runner judges nothing by
//! them but what each reading here names, and carries every answer whole.
//! A place's entry and the host part's fields are sliced as Flume printed
//! them, and never re-serialised.

use serde::Deserialize;
use serde_json::value::RawValue;
use serde_json::Value;
use std::collections::BTreeMap;

/// The entry of every place an answer of `flume --json status` holds:
/// the listing's every place, or the one place asked for.
pub fn places(answer: &Value) -> &[Value] {
    answer
        .pointer("/status/places")
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

/// Each place's entry in the text of a `flume --json status`, read, with
/// its text sliced as Flume printed it; none where the text is not JSON or
/// holds no listing.
pub fn raw_places(text: &str) -> Vec<(Value, String)> {
    #[derive(Deserialize)]
    struct Places<'a> {
        #[serde(borrow)]
        status: Status<'a>,
    }
    #[derive(Deserialize)]
    struct Status<'a> {
        #[serde(borrow, default)]
        places: Vec<&'a RawValue>,
    }
    let Ok(listing) = serde_json::from_str::<Places<'_>>(text) else {
        return Vec::new();
    };
    listing
        .status
        .places
        .into_iter()
        .filter_map(|raw| {
            let entry: Value = serde_json::from_str(raw.get()).ok()?;
            Some((entry, raw.get().to_string()))
        })
        .collect()
}

/// The place's own status of the text of a `flume --json status <place>`:
/// `{"status":{"places":<places>}}`, `<places>` the text's
/// `status.places` sliced as Flume printed it, and no other member of its
/// `status`, `host` among them. None where the text is not JSON or its
/// `status` holds no `places`. The cut of a cut is the cut, so a status
/// cut once reads the same cut again
/// (the-runners-report-holds-each-places-own-status).
pub fn own_status(text: &str) -> Option<String> {
    #[derive(Deserialize)]
    struct Answer<'a> {
        #[serde(borrow)]
        status: Own<'a>,
    }
    #[derive(Deserialize)]
    struct Own<'a> {
        #[serde(borrow)]
        places: &'a RawValue,
    }
    let answer: Answer<'_> = serde_json::from_str(text).ok()?;
    Some(format!(
        r#"{{"status":{{"places":{}}}}}"#,
        answer.status.places.get()
    ))
}

/// The own status of the place at `location`, cut from a listing's
/// entries as `raw_places` slices them: `{"status":{"places":[<entry>,…]}}`,
/// each `<entry>` an entry's text as Flume printed it in the listing. The
/// entries are the place standing at `location` alone, where one stands,
/// else each record Flume keeps of it tidied, `<location>@<at>`, in the
/// listing's order: the entries Flume's one-place answer holds. None where
/// the listing holds no entry of the place. The envelope and the commas
/// are the runner's, and every byte of each entry is Flume's, so the cut
/// is its own `own_status`
/// (the-runners-pass-carries-each-places-status-from-its-one-listing).
pub fn own_status_in(entries: &[(Value, String)], location: &str) -> Option<String> {
    let own: Vec<&str> = match entries
        .iter()
        .find(|(entry, _)| self::location(entry) == Some(location))
    {
        Some((_, standing)) => vec![standing.as_str()],
        None => entries
            .iter()
            .filter(|(entry, _)| of_place(entry, location))
            .map(|(_, text)| text.as_str())
            .collect(),
    };
    if own.is_empty() {
        return None;
    }
    Some(format!(r#"{{"status":{{"places":[{}]}}}}"#, own.join(",")))
}

/// The entry of the place at `location` in `answer`: the place standing
/// there, else the record Flume keeps of it once tidied while an end of
/// it is pending, `<location>@<at>`, the latest where it keeps several.
pub fn entry<'a>(answer: &'a Value, location: &str) -> Option<&'a Value> {
    let places = places(answer);
    if let Some(standing) = places
        .iter()
        .find(|entry| self::location(entry) == Some(location))
    {
        return Some(standing);
    }
    places
        .iter()
        .filter_map(|entry| Some((tidied_at(self::location(entry)?, location)?, entry)))
        .max_by_key(|(at, _)| *at)
        .map(|(_, entry)| entry)
}

/// Whether `entry` is of the place at `location`: the place standing
/// there, or a record Flume keeps of it once tidied, `<location>@<at>`.
pub fn of_place(entry: &Value, location: &str) -> bool {
    self::location(entry)
        .is_some_and(|named| named == location || tidied_at(named, location).is_some())
}

/// The time of a tidied place's record, where `named` is `location`'s,
/// `<location>@<at>`.
fn tidied_at(named: &str, location: &str) -> Option<u64> {
    let at = named.strip_prefix(location)?.strip_prefix('@')?;
    if at.is_empty() || !at.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    at.parse().ok()
}

/// The entry of the place whose mark is `mark`.
pub fn marked<'a>(answer: &'a Value, mark: &str) -> Option<&'a Value> {
    places(answer)
        .iter()
        .find(|entry| self::mark(entry) == Some(mark))
}

/// The entry of the place a launch's answer names, `launched.place`.
pub fn launched(answer: &Value) -> Option<&Value> {
    answer
        .pointer("/launched/place")
        .filter(|entry| entry.is_object())
}

/// A place's location, its `place` as Flume printed it: a path, or
/// `<location>@<at>` for a tidied place's record.
pub fn location(entry: &Value) -> Option<&str> {
    entry.get("place")?.as_str()
}

/// A place's mark.
pub fn mark(entry: &Value) -> Option<&str> {
    entry.get("mark")?.as_str()
}

/// Whether a place's phase is live or making, so that its run stands
/// (crew's `role_run`).
pub fn live_or_making(entry: &Value) -> bool {
    match entry.get("phase") {
        Some(Value::String(phase)) => phase == "live",
        Some(Value::Object(phase)) => phase.len() == 1 && phase.contains_key("making"),
        _ => false,
    }
}

/// Whether a place has ended, so Flume holds it no more but as a record:
/// its phase `tidied` or `gone`, `{"tidied" | "gone": {…}}`. A place over,
/// whose worktree may stand until Flume tidies it, or one that waits on
/// its caller, has not ended.
pub fn ended(entry: &Value) -> bool {
    let Some(phase) = entry.get("phase").and_then(Value::as_object) else {
        return false;
    };
    phase.len() == 1 && (phase.contains_key("tidied") || phase.contains_key("gone"))
}

/// Whether the place whose entry is `entry` is tidied and Flume keeps its
/// record while an end of it is pending for `name`: its phase `{"tidied":
/// {…, "pending_for": [<name>, …]}}`.
pub fn pending_for(entry: &Value, name: &str) -> bool {
    let Some(phase) = entry.get("phase").and_then(Value::as_object) else {
        return false;
    };
    if phase.len() != 1 {
        return false;
    }
    phase
        .get("tidied")
        .and_then(|tidied| tidied.get("pending_for"))
        .and_then(Value::as_array)
        .is_some_and(|pending| pending.iter().any(|each| each.as_str() == Some(name)))
}

/// The delivery key of each end of the place whose entry is `entry` that
/// is pending for `name`, in the order of the entry's `ends`: each end
/// `{"delivery": <key>, "pending_for": [<name>, …], …}`. An end with no
/// `delivery` string is left out, since an end with no recipient has no
/// delivery.
pub fn owed(entry: &Value, name: &str) -> Vec<String> {
    let Some(ends) = entry.get("ends").and_then(Value::as_array) else {
        return Vec::new();
    };
    ends.iter()
        .filter(|end| {
            end.get("pending_for")
                .and_then(Value::as_array)
                .is_some_and(|pending| pending.iter().any(|each| each.as_str() == Some(name)))
        })
        .filter_map(|end| end.get("delivery").and_then(Value::as_str))
        .map(str::to_string)
        .collect()
}

/// An end pending for a recipient as Flume's listing gives it: its
/// delivery's key, its delivery's number in the host's feed where Flume
/// names one, `ends[].number`, and its place as Flume printed it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Owed<'a> {
    pub key: &'a str,
    pub number: Option<u64>,
    pub place: &'a str,
}

/// Each end of every place of `listing` that is pending for `name` and
/// has a delivery, in the order of the host's feed: by its number, an
/// end that names none first, since nothing tells where in the feed it
/// lies. Flume moves a recipient's position to the number of each key it
/// confirms, delivering every earlier one owed to it.
pub fn feed<'a>(listing: &'a Value, name: &str) -> Vec<Owed<'a>> {
    let mut owed: Vec<Owed<'a>> = places(listing)
        .iter()
        .filter_map(|entry| Some((location(entry)?, entry.get("ends")?.as_array()?)))
        .flat_map(|(place, ends)| {
            ends.iter().filter_map(move |end| {
                let pending = end.get("pending_for")?.as_array()?;
                if !pending.iter().any(|each| each.as_str() == Some(name)) {
                    return None;
                }
                Some(Owed {
                    key: end.get("delivery")?.as_str()?,
                    number: end.get("number").and_then(Value::as_u64),
                    place,
                })
            })
        })
        .collect();
    owed.sort_by_key(|owed| owed.number);
    owed
}

/// The delivery key of each end of a place, `ends[].delivery`, the key
/// `flume confirm` takes, in Flume's order. An end naming none, or naming
/// one that is not a string, gives none.
pub fn deliveries(entry: &Value) -> Vec<&str> {
    entry
        .get("ends")
        .and_then(Value::as_array)
        .map_or_else(Vec::new, |ends| {
            ends.iter()
                .filter_map(|end| end.get("delivery")?.as_str())
                .collect()
        })
}

/// Why a place's work is over, Flume's `over`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Over {
    /// Landed, at the commit Flume names where it names one.
    Landed(Option<String>),
    Dropped,
    Done,
}

/// Why a place's work is over, where its phase is over, gone or tidied:
/// `{"over" | "gone" | "tidied": {"over": <over>, …}}`.
pub fn over(entry: &Value) -> Option<Over> {
    let phase = entry.get("phase")?.as_object()?;
    if phase.len() != 1 {
        return None;
    }
    let (word, held) = phase.iter().next()?;
    if !["over", "gone", "tidied"].contains(&word.as_str()) {
        return None;
    }
    match held.get("over")? {
        Value::String(over) if over == "dropped" => Some(Over::Dropped),
        Value::String(over) if over == "done" => Some(Over::Done),
        Value::Object(over) if over.len() == 1 => {
            let landed = over.get("landed")?.as_object()?;
            let commit = landed.get("commit").and_then(Value::as_str);
            Some(Over::Landed(commit.map(str::to_string)))
        }
        _ => None,
    }
}

/// Whether a place waits on its caller because its last stage delivered
/// and its kind does not land, `waiting_on.why` `delivered`.
pub fn waits_delivered(entry: &Value) -> bool {
    entry.pointer("/waiting_on/why").and_then(Value::as_str) == Some("delivered")
}

/// The sluice entry a place's submission is, as Flume found it at
/// `submission.read.found.submission`: its number, `id`, and the branch
/// whose queue holds it, `target`. sluice numbers each branch's queue on
/// its own, so a number names one entry only with its branch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Submission<'a> {
    pub id: &'a str,
    pub branch: &'a str,
}

/// The sluice entry a place's submission is, or none where Flume names
/// no number or no branch for it.
pub fn submission(entry: &Value) -> Option<Submission<'_>> {
    let found = entry.pointer("/submission/read/found/submission")?;
    Some(Submission {
        id: found.get("id")?.as_str()?,
        branch: found.get("target")?.as_str()?,
    })
}

/// Room, as Flume's host part gives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Room {
    /// `null`: no bound.
    Unbounded,
    /// The places that may yet start.
    Count(i64),
}

/// The host's room, `status.host.room`.
pub fn host_room(answer: &Value) -> Option<Room> {
    room(answer.pointer("/status/host/room")?)
}

/// A room as Flume prints one: `null` or a whole number.
fn room(value: &Value) -> Option<Room> {
    match value {
        Value::Null => Some(Room::Unbounded),
        number => number.as_i64().map(Room::Count),
    }
}

/// One of the host's streams, as Flume's host part gives its room.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreamRoom {
    pub name: String,
    pub room: Option<Room>,
    /// Whether no place waits in its queue.
    pub queue_empty: Option<bool>,
}

/// The host's streams, `status.host.streams`, in Flume's order. A stream
/// with no name is left out, since no launch can name it.
pub fn streams(answer: &Value) -> Vec<StreamRoom> {
    let Some(streams) = answer
        .pointer("/status/host/streams")
        .and_then(Value::as_array)
    else {
        return Vec::new();
    };
    streams
        .iter()
        .filter_map(|stream| {
            Some(StreamRoom {
                name: stream.get("name")?.as_str()?.to_string(),
                room: stream.get("room").and_then(room),
                queue_empty: stream
                    .get("queue")
                    .and_then(Value::as_array)
                    .map(Vec::is_empty),
            })
        })
        .collect()
}

/// The host part's fields the hello carries, each the text Flume printed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostPart {
    pub running: String,
    pub bound: String,
    pub room: String,
    pub streams: String,
}

#[derive(Deserialize)]
struct Listing<'a> {
    #[serde(borrow)]
    status: Status<'a>,
}

#[derive(Deserialize)]
struct Status<'a> {
    #[serde(borrow)]
    host: Host<'a>,
}

/// The four fields of the host part, and none of `pools`, `addresses`,
/// `bases`, `terminal_kept` or the rest, which are Flume's bookkeeping.
#[derive(Deserialize)]
struct Host<'a> {
    #[serde(borrow)]
    running: &'a RawValue,
    #[serde(borrow)]
    bound: &'a RawValue,
    #[serde(borrow)]
    room: &'a RawValue,
    #[serde(borrow)]
    streams: &'a RawValue,
}

/// The host part's `running`, `bound`, `room` and `streams`, sliced from
/// the text of a `flume --json status` as Flume printed each; none where
/// the text is not JSON or lacks one of them.
pub fn host_part(text: &str) -> Option<HostPart> {
    let listing: Listing = serde_json::from_str(text).ok()?;
    let host = listing.status.host;
    Some(HostPart {
        running: host.running.get().to_string(),
        bound: host.bound.get().to_string(),
        room: host.room.get().to_string(),
        streams: host.streams.get().to_string(),
    })
}

#[derive(Deserialize)]
struct Repositories<'a> {
    #[serde(borrow)]
    status: RepositoriesPart<'a>,
}

#[derive(Deserialize)]
struct RepositoriesPart<'a> {
    #[serde(borrow, default)]
    repositories: Vec<&'a RawValue>,
}

/// The folder an item of `status.repositories` names.
#[derive(Deserialize)]
struct Named {
    repository: String,
}

/// Each item of `status.repositories`, by the folder it names, sliced
/// from the text of a `flume --json status` as Flume printed it, the first
/// where two name one folder; none where the text is not JSON with a
/// `status`, and none of an item that names no folder. A status that
/// names no repository gives none.
pub fn repositories(text: &str) -> Option<BTreeMap<String, String>> {
    let listing: Repositories = serde_json::from_str(text).ok()?;
    let mut items = BTreeMap::new();
    for item in listing.status.repositories {
        if let Ok(named) = serde_json::from_str::<Named>(item.get()) {
            items
                .entry(named.repository)
                .or_insert_with(|| item.get().to_string());
        }
    }
    Some(items)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use serde_json::json;

    #[test]
    fn a_phase_as_flume_writes_each() {
        let at = |phase: Value| json!({ "place": "/p", "phase": phase });
        assert!(live_or_making(&at(json!("live"))));
        assert!(live_or_making(&at(json!({ "making": { "by": "launch" } }))));
        for phase in [
            json!({ "over": { "over": "done", "kept": null } }),
            json!({ "tidied": { "over": "dropped", "at": 1, "pending_for": [] } }),
            json!("over"),
            json!(null),
            json!(7),
            json!({ "making": {}, "live": {} }),
        ] {
            assert!(!live_or_making(&at(phase.clone())), "{phase} read live");
        }
        assert_eq!(
            over(&at(json!({ "gone": { "over": "done" } }))),
            Some(Over::Done)
        );
        assert_eq!(
            over(&at(
                json!({ "tidied": { "over": "dropped", "at": 1, "pending_for": ["r"] } })
            )),
            Some(Over::Dropped)
        );
        assert_eq!(
            over(&at(
                json!({ "over": { "over": { "landed": {} }, "kept": null } })
            )),
            Some(Over::Landed(None))
        );
        assert_eq!(over(&at(json!("live"))), None);
    }

    #[test]
    fn a_place_that_has_ended() {
        let at = |phase: Value| json!({ "place": "/p", "phase": phase });
        for phase in [
            json!({ "tidied": { "over": "dropped", "at": 1, "pending_for": ["r"] } }),
            json!({ "tidied": { "over": { "landed": { "commit": "c" } }, "at": 2 } }),
            json!({ "gone": { "over": "done" } }),
        ] {
            assert!(ended(&at(phase.clone())), "{phase} read not ended");
        }
        let delivered = json!({
            "place": "/p",
            "phase": "live",
            "waiting_on": { "why": "delivered" },
        });
        assert!(waits_delivered(&delivered));
        assert!(!ended(&delivered), "a delivered wait read ended");
        for phase in [
            json!("live"),
            json!({ "making": { "by": "launch" } }),
            json!({ "over": { "over": "done", "kept": null } }),
            json!({ "over": { "over": { "landed": {} }, "kept": null } }),
            json!("tidied"),
            json!({ "tidied": {}, "gone": {} }),
            json!(null),
        ] {
            assert!(!ended(&at(phase.clone())), "{phase} read ended");
        }
        assert!(!ended(&json!({})));
    }

    #[test]
    fn a_record_pending_for_a_recipient() {
        let at = |phase: Value| json!({ "place": "/p@1", "phase": phase });
        let tidied = |pending: Value| {
            at(json!({ "tidied": { "over": "dropped", "at": 1, "pending_for": pending } }))
        };
        assert!(pending_for(&tidied(json!(["boomdrive"])), "boomdrive"));
        assert!(pending_for(
            &tidied(json!(["scratch/planner", "boomdrive"])),
            "boomdrive"
        ));
        for entry in [
            tidied(json!(["scratch/planner"])),
            tidied(json!([])),
            tidied(json!("boomdrive")),
            tidied(json!([7])),
            at(json!({ "tidied": { "over": "done", "at": 1 } })),
            at(json!({ "gone": { "over": "done", "pending_for": ["boomdrive"] } })),
            at(json!({ "over": { "over": "done", "kept": null } })),
            at(json!({ "tidied": { "pending_for": ["boomdrive"] }, "gone": {} })),
            at(json!("live")),
            json!({ "place": "/p" }),
        ] {
            assert!(!pending_for(&entry, "boomdrive"), "{entry} read pending");
        }
    }

    #[test]
    fn the_ends_owed_to_a_recipient() {
        let end = |key: &str, pending: Value| json!({ "key": key, "delivery": format!("change--a/t/{key}"), "pending_for": pending });
        let entry = json!({ "place": "/p@1", "ends": [
            end("stage/code/1/delivered", json!(["boomdrive", "scratch/planner"])),
            end("stage/verify/1/delivered", json!(["scratch/planner"])),
            end("submission/1/landed", json!(["boomdrive"])),
            { "key": "stage/plan/1/delivered", "pending_for": ["boomdrive"] },
            { "key": "x", "delivery": 7, "pending_for": ["boomdrive"] },
            end("y", json!("boomdrive")),
            end("z", json!([7])),
        ] });
        assert_eq!(
            owed(&entry, "boomdrive"),
            [
                "change--a/t/stage/code/1/delivered",
                "change--a/t/submission/1/landed"
            ],
            "in the order of the ends"
        );
        assert_eq!(
            owed(&entry, "scratch/planner"),
            [
                "change--a/t/stage/code/1/delivered",
                "change--a/t/stage/verify/1/delivered"
            ]
        );
        assert!(owed(&entry, "ops").is_empty());
        for entry in [
            json!({ "place": "/p" }),
            json!({ "place": "/p", "ends": "x" }),
            json!({ "place": "/p", "ends": [] }),
        ] {
            assert!(owed(&entry, "boomdrive").is_empty(), "{entry}");
        }
    }

    #[test]
    fn the_ends_owed_to_a_recipient_in_feed_order() {
        let end = |place: &str, key: &str, number: Value, pending: Value| {
            json!({
                "key": key,
                "delivery": format!("{place}/t/{key}"),
                "number": number,
                "pending_for": pending,
            })
        };
        let listing = json!({ "status": { "places": [
            { "place": "/p", "ends": [
                end("p", "stage/code/1/delivered", json!(3), json!(["boomdrive"])),
                end("p", "submission/1/landed", json!(7), json!(["boomdrive", "ops"])),
                end("p", "stage/verify/1/delivered", json!(5), json!(["ops"])),
            ] },
            { "place": "/q@9", "ends": [
                end("q", "over/dropped", json!(4), json!(["boomdrive"])),
                { "key": "x", "number": 1, "pending_for": ["boomdrive"] },
                end("q", "y", json!("2"), json!(["boomdrive"])),
            ] },
            { "ends": [end("r", "z", json!(2), json!(["boomdrive"]))] },
        ] } });
        let owed = |key: &'static str, number: Option<u64>, place: &'static str| Owed {
            key,
            number,
            place,
        };
        assert_eq!(
            feed(&listing, "boomdrive"),
            [
                owed("q/t/y", None, "/q@9"),
                owed("p/t/stage/code/1/delivered", Some(3), "/p"),
                owed("q/t/over/dropped", Some(4), "/q@9"),
                owed("p/t/submission/1/landed", Some(7), "/p"),
            ],
            "by number, one that names none first, across places"
        );
        assert_eq!(
            feed(&listing, "ops"),
            [
                owed("p/t/stage/verify/1/delivered", Some(5), "/p"),
                owed("p/t/submission/1/landed", Some(7), "/p"),
            ]
        );
        assert!(feed(&json!({}), "boomdrive").is_empty());
    }

    #[test]
    fn a_field_of_another_type_reads_as_none() {
        let entry = json!({
            "place": 7,
            "mark": ["boomdrive:a/1"],
            "phase": { "over": { "over": { "landed": { "commit": 5 } } }, "making": {} },
            "waiting_on": { "why": 3 },
            "submission": { "read": { "found": { "submission": { "id": 3 } } } },
        });
        assert_eq!(location(&entry), None);
        assert_eq!(mark(&entry), None);
        assert_eq!(over(&entry), None);
        assert!(!live_or_making(&entry));
        assert!(!waits_delivered(&entry));
        assert_eq!(submission(&entry), None);
        let landed = json!({ "phase": { "over": { "over": { "landed": { "commit": 5 } } } } });
        assert_eq!(over(&landed), Some(Over::Landed(None)));
        assert_eq!(
            over(&json!({ "phase": { "over": { "over": "lost" } } })),
            None
        );
        assert_eq!(
            over(&json!({ "phase": { "landed": { "over": "done" } } })),
            None
        );
    }

    #[test]
    fn a_submission_names_its_number_and_its_branch() {
        let found = |submission: Value| json!({ "submission": { "read": { "found": { "submission": submission } } } });
        assert_eq!(
            submission(&found(
                json!({ "id": "18", "branch": "fix/a", "target": "bolt/b" })
            )),
            Some(Submission {
                id: "18",
                branch: "bolt/b"
            })
        );
        assert_eq!(
            submission(&found(json!({ "id": "18", "branch": "fix/a" }))),
            None
        );
        assert_eq!(submission(&found(json!({ "id": "18", "target": 4 }))), None);
    }

    #[test]
    fn a_field_absent_reads_as_none() {
        let entry = json!({});
        assert_eq!(location(&entry), None);
        assert_eq!(mark(&entry), None);
        assert_eq!(over(&entry), None);
        assert!(!live_or_making(&entry));
        assert!(!waits_delivered(&entry));
        assert_eq!(submission(&entry), None);
        assert_eq!(
            places(&json!({ "status": { "places": {} } })),
            &[] as &[Value]
        );
        assert_eq!(launched(&json!({ "launched": { "place": "/p" } })), None);
        assert_eq!(host_room(&json!({ "status": { "host": {} } })), None);
        assert_eq!(
            streams(&json!({ "status": { "host": { "streams": {} } } })),
            []
        );
        assert_eq!(
            host_part(r#"{"status":{"host":{"running":0,"bound":null,"room":null}}}"#),
            None
        );
        assert_eq!(host_part("not json"), None);
    }

    #[test]
    fn rooms() {
        let host = |room: Value| json!({ "status": { "host": { "room": room } } });
        assert_eq!(host_room(&host(json!(null))), Some(Room::Unbounded));
        assert_eq!(host_room(&host(json!(0))), Some(Room::Count(0)));
        assert_eq!(host_room(&host(json!(2))), Some(Room::Count(2)));
        assert_eq!(host_room(&host(json!("2"))), None);
        assert_eq!(host_room(&host(json!(1.5))), None);
        let listed = json!({ "status": { "host": { "streams": [
            { "name": "a", "room": "1", "queue": {} },
            { "room": 1, "queue": [] },
            { "name": "b" },
        ] } } });
        assert_eq!(
            streams(&listed),
            [
                StreamRoom {
                    name: "a".into(),
                    room: None,
                    queue_empty: None
                },
                StreamRoom {
                    name: "b".into(),
                    room: None,
                    queue_empty: None
                },
            ]
        );
    }

    /// Any JSON value: null, a boolean, a whole or a finite number, any
    /// string, and arrays and objects of them, nested.
    fn a_value() -> impl Strategy<Value = Value> {
        let leaf = prop_oneof![
            Just(Value::Null),
            any::<bool>().prop_map(Value::Bool),
            any::<i64>().prop_map(Value::from),
            any::<f64>().prop_filter_map("a finite number", |number| {
                serde_json::Number::from_f64(number).map(Value::Number)
            }),
            any::<String>().prop_map(Value::String),
        ];
        leaf.prop_recursive(4, 32, 4, |inner| {
            prop_oneof![
                prop::collection::vec(inner.clone(), 0..4).prop_map(Value::Array),
                prop::collection::vec((any::<String>(), inner), 0..4)
                    .prop_map(|members| Value::Object(members.into_iter().collect())),
            ]
        })
    }

    proptest! {
        /// The place's own status of any answer is its `places` under its
        /// own `status`, as `serde_json` printed them, whichever member
        /// comes first; the cut of the cut is the cut; and a text that is
        /// no JSON, or whose `status` holds no `places`, gives none.
        #[test]
        fn the_places_own_status(
            places in a_value(),
            host in a_value(),
            places_first in any::<bool>(),
        ) {
            let mut status = serde_json::Map::new();
            if places_first {
                status.insert("places".into(), places.clone());
                status.insert("host".into(), host.clone());
            } else {
                status.insert("host".into(), host.clone());
                status.insert("places".into(), places.clone());
            }
            let answer = serde_json::to_string(&json!({ "status": status })).unwrap();
            let cut = format!(r#"{{"status":{{"places":{places}}}}}"#);
            prop_assert_eq!(own_status(&answer), Some(cut.clone()));
            prop_assert_eq!(own_status(&cut), Some(cut));
            prop_assert_eq!(own_status(&answer[..answer.len() - 1]), None);
            let hosts_alone = serde_json::to_string(&json!({ "status": { "host": host } })).unwrap();
            prop_assert_eq!(own_status(&hosts_alone), None);
        }

        /// The own status of a place cut from any listing holds the place
        /// standing alone where one stands, else every record of it in the
        /// listing's order, each byte for byte as `serde_json` printed it,
        /// and no entry of another place; the cut is its own `own_status`;
        /// and a place the listing holds no entry of gives none.
        #[test]
        fn a_places_own_status_in_the_listing(
            listed in prop::collection::vec(
                (
                    0..3usize,
                    prop::option::of(any::<u32>()),
                    prop::collection::vec((any::<String>(), a_value()), 0..3),
                ),
                0..8,
            ),
        ) {
            const LOCATIONS: [&str; 3] = ["/p", "/p/q", "/pq"];
            let mut stands = [false; 3];
            let mut entries: Vec<(usize, bool, Value)> = Vec::new();
            for (at, record, members) in listed {
                let place = match record {
                    Some(tidied) => format!("{}@{tidied}", LOCATIONS[at]),
                    None if stands[at] => continue,
                    None => {
                        stands[at] = true;
                        LOCATIONS[at].to_string()
                    }
                };
                let mut entry: serde_json::Map<String, Value> = members.into_iter().collect();
                entry.insert("place".into(), Value::String(place));
                entries.push((at, record.is_none(), Value::Object(entry)));
            }
            let printed: Vec<&Value> = entries.iter().map(|(_, _, entry)| entry).collect();
            let listing = serde_json::to_string(&json!({ "status": { "places": printed } })).unwrap();
            let sliced = raw_places(&listing);
            prop_assert_eq!(sliced.len(), entries.len());
            for (at, location) in LOCATIONS.iter().enumerate() {
                let of = |standing: bool| -> Vec<String> {
                    entries
                        .iter()
                        .filter(|(each, stands, _)| *each == at && *stands == standing)
                        .map(|(_, _, entry)| serde_json::to_string(entry).unwrap())
                        .collect()
                };
                let mut own = of(true);
                if own.is_empty() {
                    own = of(false);
                }
                let cut = own_status_in(&sliced, location);
                if own.is_empty() {
                    prop_assert_eq!(cut, None);
                    continue;
                }
                let cut = cut.expect("a place the listing holds has its own status");
                prop_assert_eq!(&cut, &format!(r#"{{"status":{{"places":[{}]}}}}"#, own.join(",")));
                let read: Value = serde_json::from_str(&cut).unwrap();
                for entry in places(&read) {
                    prop_assert!(of_place(entry, location), "{entry} is not of {location}");
                }
                prop_assert_eq!(own_status(&cut), Some(cut.clone()));
            }
            prop_assert_eq!(own_status_in(&sliced, "/q"), None);
        }
    }

    #[test]
    fn a_tidied_record_is_its_places_entry() {
        let answer = json!({ "status": { "places": [
            { "place": "/p/fix--a@20" },
            { "place": "/p/fix--a@100" },
            { "place": "/p/fix--a@x" },
            { "place": "/p/fix--ab@200" },
        ] } });
        assert_eq!(
            entry(&answer, "/p/fix--a").and_then(location),
            Some("/p/fix--a@100")
        );
        let standing = json!({ "status": { "places": [
            { "place": "/p/fix--a@100" },
            { "place": "/p/fix--a" },
        ] } });
        assert_eq!(
            entry(&standing, "/p/fix--a").and_then(location),
            Some("/p/fix--a")
        );
        assert_eq!(entry(&answer, "/p/fix"), None);
    }
}
