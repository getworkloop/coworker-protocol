# JSON decode focus

Five warm samples in ms. Median [min–max]. Counts use the stored seconds before display rounding. Suite status is separate.

- 1. b6f76fd2c2b6ac91516026a56b79107ad4d33901
- 2. b14a23608bce4d9eccb792e9cd27119f84e3c12c

| Case | Target ms | b6f76fd2 | b14a2360 |
| --- | ---: | ---: | ---: |
| codex-thread-start-decode | — | 32.244291 [31.742041–35.139375] | 31.463916 [31.016542–31.961125] |
| codex-thread-start-decode-plain | — | 32.030875 [31.903208–33.011417] | 31.875084 [30.798708–33.212041] |
| json-decode-empty-object-schema | <1 | 0.529896 [0.521667–0.578825] met | 0.508546 [0.480675–0.540825] met |
| json-decode-true | <1 | 0.378233 [0.377838–0.389971] met | 0.375329 [0.341912–0.393721] met |
| json-decode-true-boolean-schema | <1 | 0.603717 [0.584871–0.729858] met | 0.598379 [0.559313–0.642167] met |
| json-decode-string-1 | <1 | 0.417946 [0.380925–0.441354] met | 0.401358 [0.391004–0.435642] met |
| json-decode-string-8 | <1 | 0.419196 [0.401488–0.439171] met | 0.398754 [0.395158–0.424900] met |
| json-decode-one-field | <1 | 1.554004 [1.483963–1.621504] over | 1.505279 [1.467938–1.688375] over |
| json-decode-one-field-object-schema | <1 | 1.801325 [1.712108–1.924004] over | 1.708900 [1.678354–1.812567] over |
| json-decode-one-field-property-schema | <1 | 2.256896 [2.215433–2.357071] over | 2.296104 [2.153046–2.557179] over |
| json-decode-notification | ≤1 | 2.312542 [2.193542–2.670125] over | 2.297167 [2.234541–2.532583] over |
| Original cases met | | 5/9 | 5/9 |
