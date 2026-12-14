"""Replay a manually classified sample without sending prose to a provider."""
import review

source = (review.HERE / "README.md").read_text(encoding="utf-8")
revised = "The review app sends the selected file to OpenRouter."
assert revised in source.split("## Local active-voice review")[0]
for span, label, expected in [
    ("The file is sent to OpenRouter", "passive", -3),
    (revised, "active", 3),
    ("printed by the server", "passive", -3),
    ("Writing graders", "unclear", None),
]:
    grade = review.voice_grade(label, "assistant")
    assert grade["result"] == expected
    result = "abstain" if expected is None else f"{expected:+d}"
    print(result, span, grade["rationale"])
