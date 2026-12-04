# Task088 Node.js operational timeout recovery

The original35-repository develop047 invocation admitted34 executions and timed
out on nodejs__node at600 seconds. Preserve that failure and its exact artifacts.
This addendum changes only the Node.js operational timeout to3600 seconds, for
both the exact develop047 executable and the eventual v0.6 executable. It does
not alter the fixed commit, full frozen input manifest, file-size selection,
one-thread setting, rule-edition requirements or artifact validation. Do not
replace the600-second results for the other34 repositories or relabel the failed
Node.js attempt as complete. The final comparison must identify the two protocol
bindings and compare each repository under matching per-repository settings.

Use the same restored registry entry and original manifest hashes. Run through
the existing source-bound quality harness with collectPerformance=false. No wall
time, CPU, RSS, throughput or performance comparison is collected or reported.
The3600-second bound is an operational cancellation limit only. Target project
code is never executed. Baseline and v0.6 outputs remain outside the checkout and
input directories. A longer bound is not evidence of accuracy or acceptance.
