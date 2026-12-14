"""Replay a manually classified sample without sending prose to a provider."""
import review
from compare import compare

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



def sample(voice, actor):
    return {'grade': review.voice_grade(voice, 'assistant'),
            'clarity': review.clarity_grade(actor, 'assistant')}


before = sample('passive', 'obscured')
after = sample('active', 'explicit')
changes = dict(compare(before, after))
assert changes == {'Voice': '-3 → +3 (improved)', 'Actor clarity': '-3 → +3 (improved)'}
print(changes)

# "It sends the file" loses the named sender from "sent by the app".
tradeoff = dict(compare(sample('passive', 'explicit'), sample('active', 'obscured')))
assert tradeoff == {'Voice': '-3 → +3 (improved)', 'Actor clarity': '+3 → -3 (declined)'}
print(tradeoff)
assert dict(compare(before, sample('active', 'abstain')))['Actor clarity'] == 'abstention'
assert dict(compare({}, after))['Actor clarity'] == 'missing assessment'
after['clarity']['rubric'] = 'other'
assert dict(compare(before, after))['Actor clarity'] == 'different criteria'
assert {v[0] for v in review.CLARITY.values()} == {-3, -2, -1, 1, 2, 3, None}
