use std::{fs, path::PathBuf, time::{SystemTime, UNIX_EPOCH}};

const ORIGINAL: &[u8] = b"Location: Room 3\n";
const UPDATED: &[u8] = b"Location: Room 4\n";

struct Fixtures(PathBuf);

impl Fixtures {
    fn create() -> Result<Self, String> {
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH)
            .map_err(|error| error.to_string())?.as_nanos();
        #[cfg(target_os = "wasi")]
        let root = PathBuf::from(std::env::var_os("TMPDIR").ok_or("set TMPDIR to a preopened directory")?);
        #[cfg(not(target_os = "wasi"))]
        let root = std::env::temp_dir();
        let directory = root.join(format!("rbel-edit-{stamp}"));
        fs::create_dir(&directory).map_err(|error| error.to_string())?;
        Ok(Self(directory))
    }
}

impl Drop for Fixtures {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) fn apply(path: &str, target: &str) -> Result<(), String> {
    let (grant_name, denied) = match target {
        "team-meeting.md" => ("grant", "other-meeting.md"),
        "other-meeting.md" => ("alternate-grant", "team-meeting.md"),
        _ => return Err("fixture target must be team-meeting.md or other-meeting.md".into()),
    };
    let mut evaluator = super::load_document(path, |_| {})?;
    let grant = evaluator.evaluate_bel(super::Reader::new(grant_name).read_one()?)?;
    let grant = grant.to_string();
    let mut fields = grant.trim_start_matches('(').trim_end_matches(')').split_whitespace();
    let Some(reference) = fields.next() else { return Err("missing grant reference".into()) };
    if fields.collect::<Vec<_>>() != ["editor", "apply-patch", &format!("cwp://org.example/{target}")] {
        return Err("grant does not match the selected fixture target".into());
    }
    println!("{grant}");
    let mut dispatch = None;
    for (name, file) in [("team-edit", "team-meeting.md"), ("other-edit", "other-meeting.md")] {
        let expression = format!("(plan-edit {grant_name} {name})");
        let decision = evaluator.evaluate_bel(super::Reader::new(&expression).read_one()?)?;
        let record = decision.to_string();
        if record == format!("(decision {reference} (dispatch editor apply-patch {file}))") {
            if dispatch.replace(file).is_some() {
                return Err("walkthrough returned more than one dispatch".into());
            }
        } else if record != format!("(decision {reference} nil)") {
            return Err(format!("unexpected decision for fixture {file}: {decision}"));
        }
        println!("{decision}");
    }
    let applied = dispatch.ok_or("walkthrough returned no dispatch")?;
    if applied != target {
        return Err("dispatch does not match the grant target".into());
    }

    execute_fixture(applied, true)?;
    println!("outcome {applied} applied dispatched=true grant={reference}");
    println!("{}", fixture_diff(applied));
    println!("outcome {denied} denied dispatched=false unchanged=true grant={reference}");
    Ok(())
}

pub(super) fn execute_fixture(file: &str, approved: bool) -> Result<(), String> {
    let fixtures = Fixtures::create()?;
    for name in ["team-meeting.md", "other-meeting.md"] {
        fs::write(fixtures.0.join(name), ORIGINAL).map_err(|error| error.to_string())?;
    }
    if approved {
        fs::write(fixtures.0.join(file), UPDATED).map_err(|error| error.to_string())?;
    }
    for name in ["team-meeting.md", "other-meeting.md"] {
        let expected = if approved && name == file { UPDATED } else { ORIGINAL };
        if fs::read(fixtures.0.join(name)).map_err(|error| error.to_string())? != expected {
            return Err(format!("unexpected fixture contents: {name}"));
        }
    }
    Ok(())
}

pub(super) fn fixture_diff(file: &str) -> String {
    format!("--- a/{file}\n+++ b/{file}\n@@ -1 +1 @@\n-Location: Room 3\n+Location: Room 4")
}
