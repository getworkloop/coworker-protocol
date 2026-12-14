# A blind reading room

The host supplies source excerpts for passage verification and HTML-escaped strings
for display. The room chooses what a reader sees in each stage.

```rbel code=room
(namespace nil)
(load "grades.rbel.md")
(def atlas/out parts
  (map parts (fn (v) (rbel/write-text (if (number v) (rbel/integer/to-text v) v) rbel/stdout))))

(set atlas/letters '("A" "B" "C" "D" "E" "F"))
(def atlas/letter (i) (nth (+ i 1) atlas/letters))

(def atlas/pane (side)
  (atlas/out "<section><header><label>" side " take <select aria-label='" side " take'>")
  (map atlas/letters (fn (letter) (atlas/out "<option>Take " letter "</option>")))
  (atlas/out "</select></label><small></small></header><article tabindex='0'></article></section>"))

(def atlas/example (marks i)
  (let (sample start end quote score comment feature) (nth (+ i 1) marks)
    (atlas/out "<button type='button' class='example' data-index='" i "' data-sample='" sample
      "' data-start='" start "' data-end='" end "' data-score='" score "'><b>"
      (atlas/letter sample) " · " feature (if (> score 0) " · Works" " · Falls short")
      "</b><q>" quote "</q><i>" comment "</i></button>")))

(def atlas/proposal (marks decisions proposal)
  (let (feature question evidence conflicts) proposal
    (let saved (find (fn (d) (= feature (car d))) decisions)
      (atlas/out "<form data-feature='" feature "'><h3>" feature "</h3>"
        "<textarea required maxlength='500' aria-label='Trial criterion'>"
        (if saved (cadr saved) question) "</textarea><h4>Recurring marks</h4>")
      (map evidence (fn (i) (atlas/example marks i)))
      (if conflicts (do (atlas/out "<h4>Contrasting marks</h4>")
                        (map conflicts (fn (i) (atlas/example marks i)))))
      (atlas/out "<p><button value='try'>Try next round</button> <button value='skip'>Decline</button> <b>"
        (if saved (if (= (caddr saved) "try") "Selected" "Declined") "Undecided")
        "</b></p></form>"))))

(def atlas/room (title excerpts marks texts notes decisions)
  (let proposals (atlas/assess excerpts marks)
    (atlas/out "<nav><strong>Atlas</strong> <span>Grading room</span><button id='read'>Read</button>"
      "<button id='review'>Review marks · " (len marks) "</button></nav><h1>" title "</h1>"
      "<main><p>Choose two takes. Select a passage to mark what works or falls short.</p><div class='pair'>")
    (atlas/pane "Left")
    (atlas/pane "Right")
    (atlas/out "</div></main><aside hidden><h2>Trial rubric</h2>"
      "<p>These prompts come from repeated marks. Edit the wording before deciding what to try. Nothing is published.</p>")
    (if proposals (map proposals (fn (p) (atlas/proposal notes decisions p)))
        (atlas/out "<p class='empty'>Too little evidence yet. Mark the same feature in the same direction on two different takes. Other marks stay in your notes.</p>"))
    (atlas/out "<h2>All marks</h2><div id='notes'>")
    (atlas/examples notes 0)
    (atlas/out "</div></aside><dialog><form method='dialog'><h2>Mark passage</h2><q></q>"
      "<label>Feature (choose one for rubric suggestions) <select id='feature'>")
    (map '("Other" "Opening" "Explanation" "Detail" "Ending")
      (fn (f) (atlas/out "<option>" f "</option>")))
    (atlas/out "</select></label><textarea id='comment' placeholder='Why? (optional)' maxlength='1000' aria-label='Comment'></textarea>"
      "<button value='1'>Works</button> <button value='-1'>Falls short</button> <button value=''>Cancel</button></form></dialog>")
    (map texts (fn (s) (atlas/out "<template>" s "</template>")))
    (atlas/out "<output role='status'></output>") nil))

(def atlas/examples (notes index)
  (if (< index (len notes))
      (do (atlas/example notes index) (atlas/examples notes (+ index 1)))))

(def atlas/read-room ()
  (let (tag title excerpts marks texts notes decisions)
       (rbel/json (list 'decode (rbel/read-line rbel/stdin)))
    (atlas/room title (cdr excerpts) (map (cdr marks) cdr) (cdr texts)
      (map (cdr notes) cdr) (map (cdr decisions) cdr))))
```
