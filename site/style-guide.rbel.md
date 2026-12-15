# Coworker Protocol site style guide

Use this guide when writing or reviewing a page on coworkerprotocol.org.
Help readers see what their decision changes. If a visual effect makes
the result harder to read, simplify the effect. The words and history
should tell the whole story even with motion turned off.

Give the reader a decision they can try. On the [home page](home.html), change the workshop price and check the refund against the ledger. In the [booking demo](booking.html),
a meeting confirmation goes missing. The reader can send the request
again and count the meetings. By the time they reach the explanation,
they have a reason to care about request IDs.

## Write the example first

Start with a question someone might ask after seeing the result. Keep
the people, the permission they gave, and the consequence close together.

> My agent books a meeting. The confirmation gets lost. It tries again.
> Why is there still only one meeting?

Use first person when the author owns the decision. Name the other actors
when responsibility changes hands. Address the reader directly when
there’s something for them to do, such as “Try Friday, then Tuesday.”

Introduce a term when it gives the reader a useful distinction. “I approved
one 30-minute meeting with Dan and Alice on Tuesday at 10” gives *grant*
a concrete meaning. Later, “same ID” and “new ID” distinguish retrieving
a result from asking for another meeting.

Keep the claim as narrow as the example. The calendar guarantee depends
on every write passing through the check. The simulation explains why
Friday failed. The runtime returns `403` with `permission-denied`. Tell
readers which one they’re seeing and link to the [executable test](../areas/cwr/scenarios/office/delegation.rbel.md).

For another example, the [company walkthrough](../company.rbel.md) asks
who can approve a $125 refund. A useful experiment is to compare $100
with $101. Keep the customer and reason for the refund the same so the
reader can see exactly when a founder needs to step in.

## Set the page for reading

Use one centered column. Let headings, paragraph breaks, and white space
separate ideas. Keep the experiment in the flow of the essay, next to
the question it answers. Reserve panels for tools people open to work
with code.

| Element | Treatment |
| --- | --- |
| Article | 88% of the viewport, up to 33rem. Header and footer can extend to 90%, up to 1200px. |
| Prose | Source Serif 4, 18–21px with 1.56 line height. Use italics for a term at its first appearance. |
| Essay title | Source Serif 4, weight 440, 36–58px with tight spacing. Give a long question room to wrap. |
| Section headings | Sentence case, weight 540. Use the reader’s next question when it makes a useful heading. |
| Controls and captions | Recursive, normally 15px. Use its monospace setting for inline code and compact results. |
| Links | Ink with a thin rust underline. Use the destination or action as the link text. |

Use the [CWP logo](cwp.svg) at its original proportions. Above 680px,
set it 122px wide and lift it 2px beside “Coworker Protocol” to balance
the heavier bottom edge. At 680px and below, hide the adjacent text and
remove the lift. Keep the full name available to screen readers once.
At 600px and below, let the mark scale from 80px to 108px.

### Give color a job

| Color | Use |
| --- | --- |
| White `#ffffff` and ink `#272622` | Page and primary text |
| Muted `#64635e` | Byline, secondary labels, idle diagram |
| Rust `#b43816` | Brand, links, primary action, refused request |
| Green `#00715b` | Approved request or replayed result |
| Blue `#2462aa` | Keyboard focus, with a 2px outline and 4px offset on the main page |

Rust also marks ordinary actions. Green covers two different outcomes.
Pair each result with a verb and a symbol so color alone never has to
explain what happened.

## Make a change easy to see

Put editable values inside a readable sentence. Use native selects,
italic text, and a rust underline. Keep words like “with” next to the
value they introduce. At narrow widths, wrap the sentence between
phrases. Give the experiment’s controls at least 44px of height.

Label actions by what they send. “Retry with the same ID” and “Try a new
ID” let the reader predict the difference before clicking. After a
booking, keep the details visible and fixed so only the ID changes.

Show the result beside the experiment. State what happened, why, and
what the reader can still do. Keep earlier attempts visible in a compact
history so the reader can compare outcomes without remembering IDs.

### How to draw the booking wave

Read the [diagram](diagram.svg) from left to right. The dot carries one
request ID. The curves suggest possible choices. Their height has no
numerical meaning. Every path meets the same permission check.

- Through the first two waves, draw 16 overlapping pairs and one straight
  center line. Let the pairs separate into 33 distinct paths in the last
  wave. Keep the grant and calendar stationary.
- Pick a path for each new ID. A retry follows the booked request’s path
  to the grant and back, even after an intervening refusal.
- Draw a solid connection to the calendar only when a write occurs. Keep
  the calendar mark visible once the meeting exists.

| Reader action | At the grant | Calendar |
| --- | --- | --- |
| Try Friday first | Rust ×, Refused | Empty. The grant is still available. |
| Try the approved Tuesday meeting | Green ✓, Approved | One meeting, even though the reply was lost. |
| Retry the booked ID | Green ↶, Replayed | Still one meeting. The original result returns. |
| Try a new ID after booking | Rust ×, Refused | Still one meeting. The grant was spent. |

The grant describes the latest attempt. The calendar shows what persists.
That’s why a red refusal can sit beside a filled calendar.

## Review the experience

Read the page without running the example. Can a reader still explain
the outcome and find the test? Then try the four actions above using
only the keyboard. Check that focus follows the next available action,
the status announces the result, and **Start over** clears the history
and returns focus to the day selector.

Check a 320px phone and a short laptop screen. Keep captions aligned
with their marks, the meeting count legible, and the page free of
sideways scrolling. With reduced motion enabled, show the same result
immediately. A reader should be able to follow the whole example from
the words and the history alone.

## Reuse the booking demo

Run `node build.mjs` from `site/` after installing the site dependencies
and building the runtime. Copy `wave-demo.js` from `infra/cloudflare/public/`
to the page’s directory. Load it once and add an element wherever the
reader should be able to try a booking.

```html
<script type="module" src="./wave-demo.js"></script>
<cwp-wave-demo></cwp-wave-demo>
```

Each copy has its own grant, request IDs and history. Try booking in one
copy and check that the other still offers Friday with an empty calendar.

## Where to make changes

Use [site styles](style.css) for type, color, layout, and responsive
behavior. The [wave component](wave-demo.js) draws the strands and
handles requests and motion. Edit its [controls](wave-demo.html) and
[styles](wave-demo.css) alongside it. The [site builder](build.mjs)
bundles the component for the [booking demo](booking.html).
[Tool styles](tools/style.css) cover the runnable examples and REPL.

See the [shared writing guide](../memos/policies/writing-style.md) for
voice, the [CWP guide](../areas/cwp/style-guide.md) for action names,
and the [RBel guide](../areas/rbel/style-guide.rbel.md) for executable
documents.
