# Changelog

All notable changes to this project are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Fixed

- Portal toasts are announced by screen readers: they write into live regions
  that exist from boot instead of adding a new node, errors use
  `role="alert"` and stay up for 5.2 s, and hovering or focusing a toast holds
  it up (#329).
- Place the Rust documentation for filter groups and pattern anchoring on the
  functions it describes (#298). Thanks @RiyanshJaiswal (#405).
- Portal table checkboxes are announced with the row they select ("Select
  path/to/file") instead of a bare "Select", on the Files grid, the decision
  grid and the store Review rows (#327). Thanks @jay23606 (#401).
- **Agents.** Registering a client whose config file is refused (for example
  one strict JSON cannot parse) now reports `ok: false` with the reason, and
  the Agents page shows that reason instead of "Registered X" (#306). Thanks
  @jay23606 (#403).
- The new-store wizard stops and shows the daemon's message when it refuses the
  store's settings, instead of marking the step done (#322). Thanks @jay23606
  (#412).
- **Dependencies.** serde, serde_core and serde_derive 1.0.230 in both the main
  and fuzz lockfiles, since 1.0.229 was yanked and `cargo deny` fails on it.
- **Dependencies.** serde_json 1.0.157 in both the main and fuzz lockfiles, for
  RUSTSEC-2026-0649, RUSTSEC-2026-0650 and RUSTSEC-2026-0659.
- **Dependencies.** notify 9.0.0, windows-sys 0.101.0, zip 9.9.0, sha2 0.11.3
  and tree-sitter-scala 0.26.14 in both lockfiles (Dependabot #395 to #400),
  with `THIRD-PARTY-NOTICES` regenerated for the grammar.
- **Dependencies.** tree-sitter-erlang 0.23.0 in both lockfiles (Dependabot
  #407 and #409), with `THIRD-PARTY-NOTICES` regenerated for the grammar.
- **Dependencies.** The Core ML pack's build lock moves to filelock 4.3.3 for
  the advisories against 4.2.4. filelock only guards the model download cache
  during conversion and does not change the pack's bytes, so `PACK_VERSION`
  stays at 2.
- **Dependencies.** rusqlite 0.44.0 (bundled SQLite 3.55.0), pdf-writer 0.16.0,
  cliclack 0.5.8, tree-sitter-scala 0.26.15 and ts-parser-perl 2.1.3 in both
  lockfiles (Dependabot #413, #415, #416, #417 and #419), with
  `THIRD-PARTY-NOTICES` regenerated for the two grammars.
- **Dependencies.** The Core ML pack's build lock moves to transformers 5.25.0
  for GHSA-p9cj-vqc4-6qf6 (Dependabot #420), with the huggingface-hub 2.8.0 and
  tokenizers 0.23.3 it needs. The advisory is in `transformers serve`, which the
  pack build never runs. The published pack 2 is unchanged, so nothing is
  downloaded again.

### Changed

- The minimum supported Rust is now 1.91, which notify 9 requires.

## [0.52.0] - 2026-12-04

Each store's page gains an Inside the index tab with that store's own figures,
and Stores › Inside the index no longer falls to zeros and blank cards while it
is open. The release also carries a month of community fixes to the portal's
accessibility, the CLI and the MCP server, and current dependencies. No store
format, settings or scan rules change, so nothing is re-indexed or rescanned.

### Added

- A store's page has an **Inside the index** tab (`#/store/<name>/inside`): the
  cards of Stores › Inside the index measured from that store alone, with its own
  runs and its own savings line. `GET /api/corpus?store=<name>` answers one
  store's figures and 404 for a name that is no store; without `store` the answer
  is as before.
- The README carries the Glama score badge, linking Semlith's listing on
  Glama's MCP server directory.
- `semlith languages --json` prints the language list as JSON, with each
  language's `name`, `extensions`, `filenames` and `graph` (#294). Thanks
  @jay23606 (#369).

### Changed

- A regression test keeps the portal's prose language list aligned with
  `filter::PROSE`, so the code chip and the `prefer` hint cannot drift (#297).
- `clientfile::unregister_files` has direct tests: a JSON round trip that keeps
  sibling servers, a malformed or YAML file left byte for byte as it was, a file
  without semlith left alone, and a first backup that a later change does not
  overwrite (#315). Thanks @Aaqibhafeezkhan (#377).
- The portal cadence test freezes the clock before it runs `until`, which
  read `Date.now()` a second time and could say "in under a minute" for a
  schedule 60 s out when a second ticked in between.
- The watcher measurement keeps the watcher's feed and prints it when a burst
  of saves costs more than one index rewrite, so the intermittent macOS
  failure names the batches behind the extra write.
- **Dependencies.** cliclack 0.5.7, rusqlite 0.41.1, tree-sitter-clojure-orchard
  0.2.9, tree-sitter-powershell 0.26.6, tree-sitter-scala 0.26.4,
  ts-parser-perl 2.0.4 and ureq 3.5.1 (Dependabot #337), with
  `THIRD-PARTY-NOTICES` regenerated for the four grammars.
- **Dependencies.** zip 9.4.1 (Dependabot #338, #348).
- **Dependencies.** cookie 0.18.3 in both the main and fuzz lockfiles, for
  RUSTSEC-2026-0594 (private cookie nonces could repeat in processes that
  fork).
- **Dependencies.** The fuzz crate's lockfile moves to libsqlite3-sys 0.39.1
  (RUSTSEC-2026-0459), and Dependabot now keeps `fuzz/Cargo.lock` current
  alongside the main one.
- **Dependencies.** The fuzz crate moves to zip 9.4.1 and ureq 3.5.1, matching
  the main crate (Dependabot #349, #350).
- **Dependencies.** url 2.5.9 in both lockfiles, for RUSTSEC-2026-0592 (a stack
  overflow in `Url::origin()` on nested `blob:` URLs). The fuzz crate's lockfile
  moves to rusqlite 0.43.0, matching the main crate (Dependabot #371, #376).
- **Dependencies.** anyhow 1.0.105, clap 4.6.10, ignore 0.4.35, regex 1.13.2,
  tree-sitter-php 0.25.2, ts-parser-perl 2.1.2, tree-sitter-c-sharp 0.24.0,
  tree-sitter-erlang 0.22.0 and zip 9.8.2 in both the main and fuzz crates
  (Dependabot #381 to #387), with `THIRD-PARTY-NOTICES` regenerated for the four
  grammars.
- **Dependencies.** pin-project-lite 0.2.19 in both the main and fuzz
  lockfiles. 0.2.17 was yanked, which failed `cargo deny` on every pull request.

### Fixed

- Stores › Inside the index could show every tile as 0 and every card blank until
  a reload. A change to the stores (a store added or removed, or a large store's
  background measure finishing) dropped the figures the open page was drawing and
  repainted it from nothing. The page now reads them again before it repaints, on
  any store, run or event change while it is open; a store still being measured
  reads "measuring" instead of 0; and a store with a run going is not measured
  again until the run ends, its last figures marked as measured before the run.
- The portal's folder picker and confirm dialogs take focus on open, return it
  to the opener on close, and keep Tab inside the open dialog (#330). Thanks
  @jay23606 (#391).
- An unknown or missing MCP tool name returns an invalid-parameters error for
  both key scopes (#303). Thanks @Daytonrad (#380).
- Pressing `/` with a dialog open (a confirm or the folder picker) no longer
  navigates to Search behind it (#323). Thanks @jay23606 (#355).
- The Search page's RESULTS − and + buttons search again when there is a
  query, as LEAN TO and BUDGET do, so the page no longer shows the previous
  hit count next to the new number (#324). Thanks @jay23606 (#363).
- A portal copy button that the browser refuses now says "Copy failed" and shows
  the text to copy by hand, instead of "Copied"; focus returns to the pressed
  button (#326). Thanks @jay23606 (#354).
- A portal page whose data request fails on first load shows the error with a
  Retry button, instead of its empty state ("Nothing recorded yet", a store
  "that doesn't exist", "Nothing waits for you"). The Review tab does the same
  (#321). Thanks @jay23606 (#364).
- The wizard's path and web address fields have accessible names (`Folder
  path`, `Web address`), so they stay labelled once the user has typed, and
  the top-bar New store button keeps its name when its text is hidden at narrow
  widths (#328).
- The light theme's muted text meets WCAG AA (4.5:1) on the card footer, note,
  table header and count backgrounds: `--muted` is darker, and green text uses
  `--green-ink` instead of `--green`, which was 3.47:1 on white (#331).
  Thanks @jay23606 (#362).
- Filenames such as `dockerfiles.md`, `dockerfile_test.go` and
  `dockerfile-lint.yml` resolve to Markdown, Go and YAML instead of Dockerfile.
  Dockerfile variants still match when a dot precedes the suffix (#292).
- The portal Files page's text chip includes `.tsv`, `.htm` and `.markdown`
  files (#296). Thanks @emreocell (#365).
- An empty or blank query is refused instead of searched. `semlith search`,
  `semlith brief` and `semlith symbol` exit with an error, and MCP
  `semlith_search` and `semlith_brief` answer with `isError`; neither writes a
  ledger row (#308).
- `semlith search -k` is held to 1 through 50, as MCP and remote stores
  already were: `-k 0` returns one hit instead of "no matches", and `-k 500`
  returns at most 50 (#309).
- Two threads asking for the same model file while it downloads no longer fail
  with "Lock acquisition failed": the second waits for the first and reads the
  cached file (#341).
- Turning CUDA on works again. Microsoft's GitHub repository for ONNX Runtime
  started answering 404 in November 2026, so the pack's ONNX Runtime part could
  not be fetched. It now comes from Microsoft's NuGet package
  `Microsoft.ML.OnnxRuntime.Gpu.Linux` 1.24.4, the same libraries built from the
  same commit, pinned by digest. The Linux release build takes its
  `libonnxruntime.so` from the `Microsoft.ML.OnnxRuntime` package the same way.
  A pack already installed is kept as it is.
- `--ext '*.rs'`, `--ext ''`, `--ext .` and a bare `--ext !` are refused with
  an error that points to `--path` for globs, where they used to match nothing.
  Thanks @ShahadatTest (#299, #293).
- The PostToolUse hook marks a session as using semlith after any semlith
  call. A call with a `path` filter used to fail the event's parse, so `gate`
  kept refusing raw lookups and `soft` kept nudging after the agent had
  already switched to semlith (#302).
- `semlith models` aligns the dimension column and lists the built-in models
  by name after the default, so two runs print the same output (#317).
  Thanks @Golden007-prog (#357).
- `semlith doctor` gives a client with a stale rules block a `run:` line,
  `semlith setup --register-all`, which rewrites that block, and names the file
  it rewrites. The line was missing, so "rule stale" came with no remedy (#319).
  Thanks @jay23606 (#361).
- `semlith doctor` pads the client column to the longest client name, so
  "ChatGPT desktop (the Codex app)" no longer runs into its state and every
  row's state starts at the same column (#318). Thanks @emreocell (#367).
- Counts in the portal read "1 file", "1 day", "1 chunk" and "2 refunds"
  instead of "1 files", "1 days" and "2 refund", and `plural()` compares the
  number it prints, so 1.2 days is "1 day". The Reading time figure shows
  minutes under an hour instead of "0 hours", and three tooltips print "45%"
  like the rest (#325). Thanks @emreocell (#368).

### Contributors

Thank you to everyone outside the core team whose work is in this release.

- @Aaqibhafeezkhan: test: cover client configuration unregistration (#377)
- @Daytonrad: fix(mcp): validate tool names before checking write scope (#380)
- @Golden007-prog: fix: align and sort the model list (#357)
- @Nelmad: fix(filter): require dot in Dockerfile variant names (#300); test(filter): keep the portal prose list in sync (#353)
- @ShahadatTest: fix(filter): refuse --ext globs and empty values (#299)
- @emreocell: fix: include all text extensions in portal filters (#365); fix: pad semlith doctor's client column to the longest client name (#367); fix: pluralise portal counts on the number they print (#368)
- @jay23606: fix: name the wizard path and URL inputs and the New store button (#352); Copy buttons report a refused copy and return focus to the button (#354); fix: pressing / with a dialog open no longer navigates to Search (#355); fix: give a stale rules block a doctor repair line (#361); Light theme: muted and green text meet WCAG AA (#362); Re-run the Search page when RESULTS − or + changes the count (#363); Show a failed first portal load with a Retry button (#364); feat: add --json to semlith languages (#369); fix: keep focus and Tab inside the portal's modal dialogs (#391)

New contributors:

- @ShahadatTest made their first contribution in #299
- @Nelmad made their first contribution in #300
- @jay23606 made their first contribution in #352
- @Golden007-prog made their first contribution in #357
- @emreocell made their first contribution in #365
- @Aaqibhafeezkhan made their first contribution in #377
- @Daytonrad made their first contribution in #380

@dependabot kept dependencies current in #337, #338, #345, #346, #347, #358, #359, #360, #370, #371, #372, #373, #374, #375, #382, #383, #384, #385, #386, #387, #389, #390.

## [0.51.2] - 2026-11-04

A lane whose pack was removed in Settings can be switched on again, the
credential scan refuses a connection-string password spelled in letters
only, and reports format byte counts as the portal does. Every store rescans
once on its next run. No store format change and no CLI or MCP change.

### Fixed

- **A lane whose pack was removed could not be switched on again.** Removing
  the Neural Engine pack in Settings › Performance left the lane "failed —
  reading …/manifest.json" with its switch disabled, so the only way back was
  `semlith accel on ane` in a terminal, although the Remove dialog promises
  that turning it on downloads it again. A lane that is switched off is no
  longer kept as failed, Remove lets the lane's worker go and leaves it idle,
  and the row reads "off — needs a 148 MB download" with a switch that asks
  to download and turn on.
- **A connection-string password spelled in letters only was indexed.**
  `postgres://app:<24 mixed-case letters>@…` read as a camelCase name, so the
  scan let it in: 8 of 3,000,000 forged connection strings on 0.51.1, and the
  cause of an intermittent failure of the scan calibration test. In a
  connection string's password slot such a value is the password, and it is
  refused; placeholders stay dummies. The scan rules move to version 5, so
  every store rescans once and embeds nothing again.
- Reports and the portal format byte counts alike, including 1000-1023 bytes,
  negative counts and exact rounding ties in binary units. Thanks @codekongdev
  (#301).

### Added

- CI approves the maintainer's own pull requests once every job has passed,
  and a scheduled workflow labels outside contributors' pull requests (type,
  language, first-time contributor, waiting on review).
- Every release credits its contributors: the notes end with a Contributors
  section, and each outside contributor's pull request and reported issue gets
  a comment naming the release it shipped in.

### Contributors

Thank you to everyone outside the core team whose work is in this release.

- @codekongdev: fix(report): align byte formatting with the portal (#301)

New contributors:

- @codekongdev made their first contribution in #301

## [0.51.1] - 2026-11-02

The documents agent round on the scorecard is counted in full, and the
credential scan refuses a password spelled in upper case and digits that it
used to read as a variable name. Every store rescans once on its next run. No
store format change and no CLI or MCP change.

### Fixed

- **The documents scorer dropped 5 Semlith answers.** It read an agent's
  ANSWER line with strict JSON, and a quote copied from a spreadsheet row
  holds raw tab characters, which strict JSON refuses, so the answer counted
  as no answer. On the 2026-10-19 run that was 1 answer with Semlith
  installed and 4 with Semlith and Read only. Re-scoring the same sessions,
  with no new run, gives Semlith installed 125/127 passages found and 0 of
  127 top quotes not in the named document, Semlith and Read only 126/127 and
  0 of 127, and grep unchanged at 80/127 and 41 of 127. Every arm is now
  scored on the same 127 answers. The scorecard page, the README and the
  crates.io page carry the corrected figures. The code agent round reads its
  answers the same way now. None of its saved sessions were affected.
- **An upper-case password read as a variable name.** The scan let a value
  spelled only in upper case, digits and underscores through as a placeholder
  such as `DB_PASSWORD`, so a connection string or a password a generator wrote
  in upper case and digits was indexed. A value that switches between letters
  and digits the way a generator does is now refused. On the audit corpora
  this adds 7 refused files, all trufflehog detector fixtures holding
  real-shaped keys, and none on litellm, openai-python, supabase/auth or
  stripe-go. Found by the scan's 100,000-per-shape calibration.

### Changed

- Dependencies: ureq 3.5, rusqlite 0.41, zip 9.1, tree-sitter-dart 0.3,
  tree-sitter-md 0.5.4 and the patch group, and five GitHub Actions.

## [0.51.0] - 2026-10-30

The credential scan refuses far fewer files that only look like they hold a
secret, and finds keys it used to miss, a private key inside a JSON string
among them. Every store rescans once on its next run. No store format change,
no re-embedding and no CLI or MCP change.

### Changed

- **Far fewer false refusals.** On BerriAI/litellm at 43c07a0, 0.50.0 refused
  882 of its 13,656 files and 0.51.0 refuses 103. On a private
  repository where 166 refusals had been cleared by hand, 167 refused files
  are now 4. Nearly all of the difference is the generic rule, the one with no
  issuer prefix. It reads a name as words, so `tokens`, `tokenizer`, `author`,
  `token_url`, `auth_type` and `cache_key` are no longer credential names,
  while `secret_id`, `smtp_key` and `AZURE_STORAGE_KEY` still are. It reads a
  value by its shape, so it needs a stretch a generator wrote or 32 or more
  hex (a value spelled only in base64 read with its `+` and `/` taken out),
  and a member path, a URL with no credentials, prose, a line of code
  (`&schemas.Key{`), an elided value or a sequential run of eight never
  counts. Its unquoted form (`NAME=value` on a
  line of its own) no longer runs on code, where it matched lines such as
  `a.b.token = c.d.e`. Shell, Dockerfiles, Makefiles and Terraform still count
  as configuration, and a file in no language, such as `.env` or a `.txt`
  note, still gets every rule. Both word lists say what is not a credential
  and never what is, because a list of what may come before `key` dropped a
  live SMTP key in draft.
- **The review says why in both directions.** A refusal's reason names the
  strongest signal that lowered its confidence and the strongest that raised
  it, as in "Looks like … at line 12: under tests, fixtures, examples or docs,
  or in Markdown; a secret-sounding name holding a generated value: 35 % likely
  real.", where 0.50.0 listed only what raised it. A generic match is scored
  from its own evidence (a word that only names a secret, a generated value, a
  configuration file up, a test file down), so a fixture and a live key are no
  longer both suggested **redact**. Same fields in `/api/refused`,
  `semlith refused` and Files › Decisions.
- **An AWS access key id is read as AWS issues it.** 16 base32 characters
  after `AKIA` or `ASIA`, as gitleaks' rule reads them, so a hand-made id
  holding 0, 1, 8 or 9 is not a match.

### Fixed

- **A private key inside a string was indexed.** Its body was read only after
  a real line break, so a key whose line breaks are escaped (`\n`, `\r\n`,
  `\\n`), as in every Google service-account `.json` and every key in a
  TypeScript, Go, Python or Rust string, was taken for a bare header with no
  key under it and let through as a test dummy. The body is now read through
  the escapes and through quotes that join one string to the next, and such a
  file is refused as a private key block.
- **Credentials that were not found at all are refused.** A connection string
  with a password (`postgres://user:password@host`, and MySQL, MariaDB,
  MongoDB, Redis, AMQP and SQL Server URLs), an Authorization header value
  (`Bearer`, `Token`, or `Basic` decoded to its password), Slack and Discord
  webhook URLs, a Discord bot token, a base64-encoded private key as a
  Kubernetes Secret holds one, PGP and PuTTY private keys, and a password of
  12 to 19 characters assigned to a password name when it mixes three kinds
  of character and holds no word. Each is judged on its secret part only,
  which is all a mask shows and a redaction replaces.

### Added

- **Seventeen named formats.** Hugging Face, GitLab, HashiCorp Vault, Groq,
  OpenRouter, Perplexity, Replicate, xAI, LangSmith, Pinecone, DigitalOcean,
  Databricks, PyPI, Shopify, Linear, Doppler and Azure AD client secrets each
  get a row in `filter::SHAPES`, with the length and alphabet of gitleaks
  8.30.1's rule of the same name, or trufflehog's detector where gitleaks has
  none, cited beside it. Several were found before only when the generic rule
  happened to see them.
- **Proof that a value is not live makes it a test dummy.** A GitHub or npm
  token whose checksum fails, or a JSON web token whose signature is shorter
  than any signing algorithm makes, was never issued (rule (d)); a failed
  checksum used to lower the confidence and still refuse the file. Rule (b)
  gains the markers `TEST`, `TESTING`, `MASKED`, `SAMPLE`, `INVALID` and
  `NOTREAL`, a sequential run inside one part of the body, a repeating pattern
  (`aaaaBBBBcccc`), a body of words (`sk-YOUR_OPENAI_API_KEY_HERE`), a test word
  as a whole part of a generic value, and a placeholder password in a
  connection string. Rule (a) gains unsigned JSON web tokens (no signature, or
  `alg` none), the example tokens of RFC 7515 and jwt.io, and Supabase's local
  development keys.
- **Allow tags.** A match whose own line carries `semlith:allow`,
  `gitleaks:allow`, `pragma: allowlist secret` or `trufflehog:ignore` is a test
  dummy under rule (e), so a repository already tagged for those tools needs no
  edit. The line of the match only, never a neighbour.
- **`tests/scan_recall.rs`.** A live-shaped value of every row and of every
  kind the generic rule finds, written into twelve kinds of file, must be
  refused and never suggested for indexing. It names the cases the drafts of
  these rules broke (an SMTP key, Vault's `secret_id`, Vault and Discord
  tokens, a key path holding `/test/`), so they stay refused.

### Upgrading

- Scan rules move to version 3. Every store reads and scans each file once on
  its next run, embedding nothing it already holds. A file the new rules let in
  is indexed and its refusal row cleared, and a file holding a newly found
  credential leaves the store. Acceptances are kept and never loosen. A file
  accepted with redaction keeps redacting every value its acceptance holds a
  fingerprint of, even one the new rules call a dummy or no longer find, and
  what 0.50.0's generic rule matched. A new match in an accepted file refuses
  it again, as before.
- Rolling back to 0.50.0 keeps what 0.51.0 let in, because 0.50.0 reads rules
  version 3 as current and does not rescan. `semlith scan` on 0.50.0 lists every
  file its rules would refuse, and `semlith scan --forget` or `semlith forget`
  evicts them. See docs/compatibility.md and docs/security.md.

## [0.50.0] - 2026-10-29

The CPU lane can be switched off again, beside another lane, and a Mac with
defaults runs the Neural Engine alone from the first batch. No store format
or `settings.json` change and no re-index.

### Changed

- **The CPU switch turns off beside another lane.** From 0.37.0-rc.6 the CPU
  lane was always on and `semlith accel off cpu` always refused. It is now
  accepted while another lane (GPU, Neural Engine, CUDA, TensorRT for RTX,
  OpenVINO, llama.cpp or a registered remote lane) is on and can run on this
  machine, from the CLI or the Settings › Performance switch. With no such
  lane the CPU is on and locked, and `accel off cpu` exits non-zero with "the
  CPU lane stays on while no other lane is on; switch one on first". Turning
  off the last other lane is allowed; the CPU is then held on, and its saved
  off applies again when a lane comes back. `accel on cpu` now saves `true`
  instead of clearing the saved value.
- **The CPU is off by default beside the Neural Engine.** With nothing saved
  it is off while the Neural Engine is on and available (a Mac with Apple
  silicon) and on otherwise, so a Linux or Windows machine with a GPU lane
  keeps the CPU beside it. A saved choice wins, so a saved `cpu: true` now
  runs the CPU beside the Neural Engine, where 0.49.0 dropped it once the
  Neural Engine was ready. With no lane ready and none on its way the CPU
  still carries the run whatever its switch says, and it still re-embeds any
  vector a lane returned unsound.
- **The GPU waits beside a starting Neural Engine.** It embedded while the
  Neural Engine started or compiled. With the Neural Engine ready or on its
  way the GPU now runs beside it only when `gpu-beside-ane` is on. A failed
  Neural Engine is not used, and the GPU and CPU take over as before.
- **`GET /api/accel`'s CPU row tells the truth.** `saved` is the saved choice
  or the default, `source` is `default`, `saved` or `environment`, `locked` is
  true only while no other lane is on, and `locked_reason` carries the new
  message only then, `null` otherwise. The portal's CPU row is a normal switch
  while unlocked and says "always on" only while locked. The library exports
  `accel::CPU_LOCKED` and keeps `accel::CPU_ALWAYS_ON`. `SEMLITH_ACCEL` still
  overrides every switch. Rolled back to 0.49.0, a saved `cpu: false` reads as
  on there again.
- **An index run reads the lane switches every 100 ms, not on every turn.**
  The scheduler's loop turns thousands of times a second while batches are
  out, and each turn read `settings.json` and probed every lane switched on.
  On the M1 that cost a run about a tenth more CPU time than lanes pinned by
  `SEMLITH_ACCEL`. Lane readiness and failure are still read on every turn,
  and a switch lands within 100 ms.
- **`tests/airgap.sh` checks the note, not the file name.** The pictured query
  must print no "image results skipped" note, instead of the results being
  grepped for `logo.png`.

## [0.49.0] - 2026-10-28

A machine with no network indexes and searches a folder that holds images,
once its model cache is copied from a connected machine. No store format
change and no re-index.

### Added

- **`semlith setup --all-models`.** Beside the embedding model it fetches the
  rescoring model and both CLIP encoders, pinned and digest-checked, into the
  model cache (`SEMLITH_MODEL_CACHE` when set). It states the total and asks
  first; `--yes` answers. A model already cached is skipped, so a second run
  downloads nothing. With `--airgap` or `SEMLITH_AIRGAP` it exits non-zero
  before any step runs. Without the flag setup downloads what 0.48.0 did.
- **The Privacy page lists every model weight.** Rows for the rescoring model,
  CLIP's vision encoder and CLIP's text encoder, each with its source, size,
  when it is fetched and whether it is on disk.
- **`tests/airgap.sh`.** A local gate, never run in CI: given a Linux release
  archive it seeds a cache with `setup --all-models` in a connected container,
  then indexes and searches by CLI and stdio MCP in a `--network none`
  container with `SEMLITH_AIRGAP=1` and the cache mounted read-only.

### Fixed

- **A pictured query no longer fails when CLIP's text encoder is missing.**
  Under airgap, or offline, a query that describes something seen ("logo",
  "a red circle") failed the whole search with the airgap refusal or a DNS
  error, and the text results went with it. The image lane's error now costs
  the pictures only: the search answers from its other lists with one note
  naming why, on stderr for the CLI, in the result text for `semlith_search`
  and `semlith_brief`, and above the portal's results. Nothing is remembered,
  so the next search after the cache is seeded finds images again.
- **Indexing an image fetches both CLIP encoders.** The text encoder waited
  for the first pictured query, so a cache seeded by indexing on a connected
  machine had only half of CLIP, although docs/security.md said both came
  with the first image. It is now fetched and digest-checked with the vision
  encoder, and still loaded only at the first pictured query. Under airgap a
  missing text encoder is not an indexing error.
- **A cached rescoring model loads under airgap.** The airgap check asked
  about the reranker by its display name, which no cache directory carries,
  so `SEMLITH_AIRGAP` refused a reranker that was on disk. It now asks by
  repository.

## [0.48.0] - 2026-10-27

docs.rs, crates.io, `semlith --help` and the README describe Semlith in the
same words and link semlith.com. The binary does, sends and stores exactly
what 0.47.1 did.

### Changed

- **The crate docs open with the repo tagline.** docs.rs read "a local
  semantic cache for AI agents", which no other page says. It now opens with
  "Local search over your code and documents for AI agents." and says in two
  plain sentences what the binary does. The stale line on the CLI struct goes
  too. `tests/readme.rs` fails if "semantic cache" is in `src/` or
  `Cargo.toml`, or if `semlith --help` or the crate docs open with anything
  but the tagline.
- **crates.io links the website.** `Cargo.toml` sets `homepage` to
  https://semlith.com, where it named the GitHub repository (still the
  `repository` link), and adds `documentation` for https://docs.rs/semlith.
- **The README links the website.** The links row under the badges starts
  with Website, and the Documentation table lists semlith.com/llms.txt, the
  website as one text file for agents. The first-screen test holds the
  Website link before Install.

## [0.47.1] - 2026-10-25

### Fixed

- **A folder named in a path filter matched nothing.** `semlith_files` with `path: ["src/oauth"]`, and `--path src/oauth` on the CLI, answered "No file in the semlith store matches that." because a path filter is a glob and a bare folder matched only a file of that exact name. A path with no `*`, `?` or `[` now also means the folder of that name, `src/oauth/**`, for exclusions too (`!vendor`). A glob means what it did, and a path that names a file still matches only that file. Found by the Semlith Cloud directory self-test, where an agent asked for the files in a folder got none.

## [0.47.0] - 2026-10-24

The README and the portal talk about Semlith. The binary does, sends and
stores exactly what 0.46.4 did.

### Changed

- **The README names Semlith Cloud only as a separate hosted service.** The
  Local by design bullet reads "no network at query time unless you sign in
  to Semlith Cloud, a separate hosted service, with `semlith cloud login`",
  and the `semlith cloud` row reads "Connects to Semlith Cloud, a separate
  hosted service. Nothing contacts the network until `semlith cloud login`."
  The airgap list still names it, as a network disclosure. `tests/readme.rs`
  fails on any other mention and on "for teams", "organisation knows" or
  "team ledger".
- **Settings › Cloud, signed out, states the one sentence on both
  products.** "Semlith runs on your machine and is free. Semlith Cloud is
  the paid, hosted version. It keeps one index that every agent can reach,
  on any laptop, in the cloud or in CI, for you alone or your whole team."
  It replaces "An organisation's stores, hosted" and "a team ledger", and the
  first point now says cloud sessions and CI can reach one URL. The portal's
  sales-word test excepts that sentence and no other use of "team".
  `docs/portal.md` describes the card as it reads.
- **The MCP registry entry publishes itself.** The crates.io publish
  dispatch in `release.yml` goes on to publish `server.json` as
  `io.github.semlith/semlith`, logged in with the workflow's GitHub OIDC
  identity, once crates.io serves the version's README. `mcp-publisher` is
  pinned by digest. A re-run after a registry failure skips the crate.

## [0.46.4] - 2026-10-24

Docs and metadata only. The binary behaves as 0.46.3.

### Changed

- **The README's first screen is back in the usual order.** The logo, the
  name, the tagline, the badges directly under it, the section links and the
  portal screenshot, with nothing else above Why Semlith. The install block
  and the three commands were already in Install and Quick start, the
  recording moves into Quick start, and the documents finding (63 % against
  98 %, 41 of 127 grep quotes not in the named document against 0 of 126,
  92 % either way on single-repo code) opens Benchmarks. `tests/readme.rs`
  now fails when anything is pushed between the tagline and the badges or
  above the screenshot.
- **README claims match the code.** Eight MCP tools are listed by default
  and sixteen in all. `--airgap` refuses every outbound request before a
  connection opens, which covers uncached model and pack downloads,
  `semlith upgrade`, the price table, Semlith Cloud and `semlith add`, here
  and in `docs/security.md`. Edit to searchable is the measured 1.24 s from
  `docs/performance.md`. Setup registers the six clients that have a
  registration CLI, and `semlith setup --register-all` writes the other six.
  Known limits says the binaries are not notarised or Authenticode-signed,
  beside the signed `SHA256SUMS` and the attestation each release carries.
- **README prose.** Plain sentences, "Semlith" capitalised where it names
  the product, no em dashes. AGENTS.md holds the first-screen order and these
  rules.
- **Crate and registry description.** Cargo.toml now reads "Local search
  over your code and documents for AI agents. One binary that indexes your
  repositories, PDFs and Office files and serves them over MCP." The
  `server.json` description is its first sentence, inside the registry's
  100-character limit.

## [0.46.3] - 2026-10-24

Test harness only. The binary behaves as 0.46.2.

### Fixed

- **The browser drive no longer fails a release for a request the browser
  never sent.** The Windows runner's Chrome sometimes cannot open a loopback
  socket (`net::ERR_NO_BUFFER_SPACE`), which failed the Windows drive once in
  0.46.1 and once in 0.46.2 although the daemon never saw the request and the
  runner's TCP table was far from full. A check that fails with that error in
  its page errors now runs once more, and the transcript says so. Any other
  failure, or a second one, still fails the job. `tests/drive/drive_test.py`
  holds the rule and CI's scripts lane runs it.

## [0.46.2] - 2026-10-24

Metadata only. The binary behaves as 0.46.1.

### Added

- **`glama.json`.** Names the maintainer, so the semlith page on Glama
  (glama.ai/mcp/servers) can be claimed and its Docker build set. Glama's
  check is what punkpeye/awesome-mcp-servers asks for before it lists a
  server.

## [0.46.1] - 2026-10-24

Docs, metadata and one workflow. The binary behaves as 0.46.0.

### Added

- **Listed in the official MCP registry.** `server.json` names the server
  `io.github.semlith/semlith`, a cargo package run as `semlith mcp` over
  stdio, and the README carries the `mcp-name` line the registry checks on
  crates.io. `tests/readme.rs` fails when `server.json`'s version and the
  crate's disagree.

### Changed

- **The README leads with what semlith changes for an agent.** The first
  screen states the documents agent round (an Opus agent found 63 % of
  passages with Grep, Glob and Read and 98 % with semlith; 41 of 127 grep
  quotes were not in the document they named, 0 of 126 with semlith) beside
  the single-repo code result where it does not help (92 % either way). A
  recording of `semlith search` answering from a PDF and a Word file,
  rendered by vhs from `docs/images/demo.tape`, replaces the portal
  screenshot, which moves to The portal.
- **Dependencies.** libc 0.2.191, tree-sitter, tree-sitter-scala 0.26.3 and
  zip patch updates (Dependabot #259), with `THIRD-PARTY-NOTICES`
  regenerated for the scala grammar.

### Fixed

- **The clean-install workflow's Windows tamper check works again.** It
  rewrites `install.ps1`'s origin line wherever the script indents it; from
  0.46.0 the line sits inside a script block, so the check failed in setup
  instead of testing a tampered release.

## [0.46.0] - 2026-10-24

The two security audits of 0.45.1 (2026-10-23) found nothing Critical or
High. This release closes all eighteen of their findings, or records why one
is accepted. Each fix comes with a test that fails on 0.45.1.

### Security

- **Only a commit on main can become a signed release (SEC-001).** Before,
  any pushed `v*` tag was built, signed with the project key, attested and
  published as Latest, so anyone who could push a branch and a tag could ship
  a release every installer accepted. The release workflow now refuses a tag
  whose commit `main` does not contain, before anything is built. Only an
  organisation admin can create a `v*` tag. The signing key lives in a
  `release` environment that only `v*` tags can deploy to.
- **Each release job holds one permission (SEC-007).**
  - `sign` holds the key and no write token. `attest` holds the OIDC token.
    `release` writes the release and runs the one third-party action.
  - Tag builds use `--locked` with no build cache.
  - Checkouts drop their credentials.
  - Latest moves only to the highest version released.
  - The shared-library and glibc gates fail on empty `readelf` or `objdump`
    output instead of passing.
  - The packs workflow builds with a read-only token and publishes in a
    separate job that runs no third-party code.
- **The installers check who built a release, and refuse an old one
  (SEC-007, SEC-015).** `install.sh` and `install.ps1` ask `gh` for an
  attestation signed by `release.yml` for the tag being installed. They refuse
  a resolved `latest` older than v0.46.0, and any tag that is not a whole
  `vMAJOR.MINOR.PATCH`. `install.sh` refuses busybox wget. `install.ps1`
  runs in one script block, so `irm | iex` leaves nothing in the caller's
  session, and it restores the process-wide TLS setting afterwards.
- **`semlith add` never fetches through a proxy (SEC-003).** ureq read
  `ALL_PROXY`, `HTTPS_PROXY` and `HTTP_PROXY`. Through a proxy, the proxy
  resolves the name, so the private-address guard checked only the proxy's
  address. A failed fetch now names any proxy variable that is set.
  198.18.0.0/15, 192.0.0.0/24, 192.88.99.0/24 and fec0::/10 are private
  (SEC-009).
- **`semlith upgrade` unpacks the bytes it checked (SEC-004, SEC-014).** It
  used to write the checked archive out and open it again, in a work
  directory that might already exist. It now unpacks from memory into a
  directory it has just created, owner-only. Both archive readers refuse an
  entry with a colon (a Windows drive-relative path or alternate data stream)
  or a Windows device name.
- **Packs and the embedding model are used as they were checked (SEC-004).**
  A pack is extracted from the bytes that matched its digest. A bare-version
  stamp from before 0.41.0 no longer counts as installed. The embedding
  model's files are checked against their pinned digests once per process,
  as they are loaded.
- **On macOS, a native parser cannot grow past its worker's memory limit**
  (the second audit's Medium). Darwin refuses a lower `RLIMIT_AS`, so the
  limit used to cover only Rust's allocations, and the deadline bounded the
  rest. The daemon now reads each worker's memory footprint every 25 ms and
  ends one that passes its idle footprint plus the limit. The file is refused
  with the peak and the cap, and the next file parses. A poll can overshoot by
  what a parse allocates in 25 ms, about 13 MiB on an M1. A worker that has
  already read other files gets the file once more on a fresh worker before
  it is refused, because malloc keeps what earlier files freed.
- **Isolation headers (SEC-015).** Every portal response sends
  `Permissions-Policy`, `Cross-Origin-Opener-Policy: same-origin` and
  `Cross-Origin-Resource-Policy: same-origin`.
- **Every lockfile is audited (SEC-010, SEC-011, SEC-013, SEC-016).**
  - `cargo deny` checks every feature's dependency graph (the Linux release
    builds with `dynamic-ort`), and denies yanked crates and wildcard
    requirements.
  - The fuzz harness's lockfile moves to rustls-webpki 0.103.16,
    webpki-roots 1.0.11 and zip 9.0.5.
  - The Core ML pack installs a lock with every package pinned by hash, and
    CI audits it beside both Cargo lockfiles.
  - `ttf-parser` and `paste` stay unmaintained with no replacement upstream,
    so their ignores carry today's reasons. ttf-parser reads only fonts
    semlith picks for its own PDF reports. lopdf calls it only to write a PDF,
    never when an indexed PDF is read. The font readers that do see indexed
    PDFs run in the parse worker. `tests/parse_pdf.rs` indexes a PDF whose
    embedded Type 1 font overflows its reader's stack, and one whose CFF font
    panics. The first is refused as a crash, the second as having no text, and
    the daemon stays up.
- **A secret scan gates every push (SEC-002).** gitleaks runs over the tree,
  with a rule for crates.io tokens. Publishing has gone through Trusted
  Publishing since 0.41.0, and the stale local token is gone.

### Changed

- **CI decides more carefully what is prose (SEC-005, SEC-006).**
  `changes.sh` used to treat the agent rules, skill and clients guide that
  `semlith setup` writes into users' clients as prose, because they live
  under `docs/`. It now treats them as code. A rename counts as both of its
  paths. A previous head is trusted only if its run, on the same branch, ran
  the heavy lanes green. Self-tests cover it and the new tag check.
- The bug hunt in `native-smoke.yml` reads its own budget-capped
  `ANTHROPIC_BUGHUNT_KEY` and skips without it. Its tools are installed at
  pinned versions.

### Accepted

- A process running as you that writes the model cache while the daemon runs
  could change an unpacked pack's files, or the model graph ONNX Runtime opens
  by path, after the check. Such a process can already replace the binary.
  `docs/security.md` says so (SEC-004).
- Two expired confidential-VM attestation tokens remain in the history behind
  the v0.37.0-rc.5 and rc.6 tags, which the tag ruleset keeps immutable. They
  grant nothing (SEC-012).

## [0.45.1] - 2026-10-21

### Changed

- **The README and the clients guide say what the binary does.** "Local by
  design" now says a search stays on the machine until a cloud org is
  connected (then it reaches that org too, as `docs/security.md` says), and
  that model weights and acceleration packs are the downloads, each pinned by
  digest. The installer paragraph names the ed25519 signature check on
  `SHA256SUMS` before the archive check. The clients row and setup paragraph
  say `tests/clients.rs` runs every documented setup stanza against the
  binary, rather than that the clients are launched. `docs/clients.md`'s gate
  figures follow the scorecard: about 45 of 50 sessions, about 12 % more cost,
  and 127 of 127 document sessions calling semlith. Docs only; the binary is
  0.45.0's.

## [0.45.0] - 2026-10-21

### Added

- **Settings › Cloud shows the org's stores this machine has not connected.**
  The registry's remote list is what `semlith cloud connect` wrote, so a
  store the org created in the cloud afterwards never appeared locally, and
  the page offered to connect only when no store was connected at all. Now
  the org card lists each store the host offers that is not connected here,
  with a `not connected here` pill and its state, files and chunks, and
  **Sync new stores** adds them through the same connect the CLI runs. It is
  add only, and nothing is flagged unless the host answered. No new request:
  it reads the status the card already fetches.
- **`semlith cloud status` says which stores are connected here.** Each store
  line ends `connected here` or `not connected here`, read from the local
  registry for that org and host, and when any is not, a closing line names
  `semlith cloud connect <org>`.
- **The Stores page's Remote stores card** says Settings › Cloud connects
  stores added in the cloud later.

### Security

- **rustls-webpki 0.103.16 and webpki-roots 1.0.10** (RUSTSEC-2026-0382,
  RUSTSEC-2026-0381, both 2026-10-19): certificate verification could accept
  the distrusted emSign intermediates. semlith's HTTPS calls (the cloud,
  model downloads, `semlith add`, update checks) go through them.

## [0.44.1] - 2026-10-19

### Added

- **The documents benchmark is in the repository.** `bench/scorecard/documents/`
  holds the 127 frozen questions about passages inside 53 public documents
  (PDF, Word, PowerPoint, Excel, OpenDocument, EPUB, RTF, notebooks, CSV), a
  fetch step that downloads each from its publisher and checks its SHA-256,
  the four retrieval arms and the headless Claude Code round, and the raw
  scores of the run behind the numbers. Re-run on 0.44.1: `semlith_search`
  finds the passage within 4k tokens for 116 of 127 questions, against 34 for
  `rga` and 7 for `rg`; on Opus, an agent with semlith finds 124 of 127 and
  quotes nothing it did not read, an agent with Grep, Glob and Read 80, with
  41 of its 127 top quotes not in the document it names.
- **The README's first screen** carries the install line, a three-command
  quick start and the link to the scorecard.

### Fixed

- **A call with no receiver resolves to the function it names, not a tie
  with a method.** `crate::accel::lane("ane")` in daemon.rs, and a bare
  `lane(id)` beside `impl Enabled { fn lane(&self, ..) }`, were left
  ambiguous between the free fn `accel::lane` and `Enabled::lane`, so
  `semlith_neighbors`, `semlith_impact` and the cloud's impact check did not
  list them as callers (semlith#245 changed `lane`'s return type and the
  check said nothing outside the PR broke). In Rust, Python, Go and
  JavaScript/TypeScript a call that is neither `x.f()` nor `Type::f()` cannot
  reach a method, so when a free function answers to the name it is the one
  meant. `Type::f()` still means the method, and languages where a bare call
  inside a class can be `this.f()` (Java, Kotlin, C#, Swift, Ruby, PHP and the
  rest) are unchanged. Resolution happens when an edge is read, so existing
  stores answer this way without a re-index.
- **A method that calls the free function of its own name records the
  call.** `fn lane(&self, id) { lane(id) }` was read as recursion and
  dropped, and so was the bare `go(..)` in `go(self.go())`.
- **Two definitions of one name in one file keep their own calls.** Every
  call `B::new` made was written onto `A::new`, the first `new` in the file,
  and the call sites `B::new` had were lost; the same for each class's
  `__init__` in a Python module. Each call now leaves from the definition
  that holds it.
- **Members and top-level functions are told apart in every language.** A
  function declared in a class, interface or object body is a `method` (Python,
  Kotlin, Scala and C++ grammars called them functions), so a top-level
  `fun helper()` in `A.kt` no longer reads as a member of `class A`: a bare
  call from the top level means it, and a bare call inside `class A` means the
  member. In a class body where a bare call can be `this.f()` (Java, Kotlin,
  C#, C++, Swift, Scala, Dart, Ruby), and in a Python class body itself, a
  call to a name the class defines settles on that member.
- **Go methods are qualified by their receiver type** (`T::F`, was the
  package's `a::F`), so `t.F()` on a method's own receiver and `T.F(t)`
  settle on the method; a C++ out-of-line definition is qualified by the
  scope it names (`Foo::bar`, `ns::helper`) in whatever file it sits.
- **A Rust integration test is not a library function.** A file under a
  crate's `tests/`, `benches/` or `examples/` is reachable only from beside
  it, so `semlith::accel::lane(..)` from another repository no longer ties
  with a `lane` helper in `tests/accel.rs`. An enum variant receiver names its
  enum: `Kind::Catchup.lane()` resolves to `Kind::lane`, inside a macro's
  arguments too.
- **A call into the standard library no longer lands on a namesake in your
  code.** A module path that names none of the store's files, modules or
  imports (`std::env::current_dir()`) stays unsettled instead of resolving to
  the one `current_dir` the corpus happens to define; an inline
  `mod m { fn f() }` is named by `m::f()`.
- **JavaScript member calls are calls through a receiver.** `store.search()`
  and `view.sel.clear()` carry their object as a hint, as in TypeScript
  (they read as bare calls), and `this.f()` / `super.f()` are receiver calls;
  a `this` whose type nothing names settles on the one method of that name in
  the file.
- **A grouped Rust `use` places what it imports.** `use super::{Item,
  gdrive::{base, url}}` now ranks gdrive.rs for a bare `url(..)`; the import
  list was split only on `/ . : \`, so braces and commas hid every module.
- **A Rust `fn` in a module body is a function** (`mod tests { fn b() }` was
  tagged a method), and a method of `impl Trait for Box<dyn Error>` belongs to
  the trait.
- The extractor changes above take effect as files are re-indexed; the
  resolver changes answer at once.
- **A live Slack token no longer reads as a typed placeholder by chance.**
  The secret scanner looked for a run like `12345678` across the whole token,
  so `…3312-3456786…` spelled one over the `-` and a real token scored 55,
  under the floor it refuses at; runs are read inside one segment now.
- **Portal dialogs scroll instead of clipping.** On a short window the
  folder picker's list, or a long confirm, was squashed with no scrollbar;
  the dialog scrolls now.

## [0.44.0] - 2026-10-18

### Added

- **Any number of remote workers.** A program that embeds semlith registers
  remote workers with `accel::add_remote("remote-<name>", remote)` and takes
  them away with `accel::remove_remote`, while it runs. Each is a lane of its
  own: a row in the Machine snapshot and in `doctor --gpu`, a switch saved
  under its id (off until turned on), and a share of every index run's
  batches. A lane removed mid-run hands its batches back to the run, and no
  chunk is lost. No count is fixed in code. `accel::set_remote` still
  registers the lane called `remote`. The binary registers none, so nothing
  changes for it. semlith-cloud 0.10.0 uses this for several confidential GPU
  workers at once.

### Fixed

- **Calls inside Rust macro arguments are calls.** `json!({ "x": f(1) })`,
  `format!("{}", a::g(2))` and `assert!(x.h())` now give `calls` edges to `f`,
  `g` and `h`, so `semlith_neighbors`, `semlith_impact` and the cloud's impact
  check see them (#244, which missed a caller of `mcp::tool_list_tokens`
  inside a `json!`). Attribute arguments and `macro_rules!` bodies still call
  nothing. Existing stores gain the edges as their files are re-indexed.
- **The CPU-backed worker lane is not refused as a software renderer.** The
  GPU speed floor (#197) applied to the `worker` lane too, which is on the CPU
  by design, and on a busy machine refused it.

### Upgrading

- Library: `accel::lane` returns an owned `Arc<Lane>`; `accel::Enabled.remote`
  is now `remotes` (the remote lanes switched on); `accel::Switches` gains
  `remotes` and is no longer `Copy`. See docs/compatibility.md.

## [0.43.0] - 2026-10-17

### Fixed

- **A printed report keeps every column.** Printed or saved as PDF from a
  browser, 0.42.0's access report lost HITS, EXCERPT TOKENS and WHOLE-FILE: a
  query with no spaces made its cell wider than the page, and print turns the
  table's sideways scroll into a clip (a 2,616 px table on a 685 px A4 page).
  A run over 12 characters in a cell now breaks anywhere in print, so every
  table of all five reports fits the page; stamps and tool names stay whole,
  and the screen keeps its sideways scroll.
- **semlith's own PDF prints ids and paths whole.** An id or path wider than
  its column wraps, after a `/` where it has one, instead of keeping its head
  and tail around an ellipsis, and a table too wide even at the smallest size
  narrows its widest wrappable columns so it ends inside the margin. A
  header is wrapped by the width it is drawn at, letter spacing included, so
  one that just fit no longer runs past its column.
- **The change brief finishes.** `semlith report change` looked up each
  changed file's history with two scans of `symbols_past`; on a store with
  961,068 history rows 0.42.0 was still running after two minutes (over twelve
  on the owner's daemon). An index on `(path, retired_at)`, made on open,
  brings it to 5-20 s. The Reports page and `semlith_report` share the path.
- **A team member's local use counts in the cloud.** Ledger sync rows carry
  hits, whole-file tokens, tier and query id, so the org's ledger can credit a
  local saving instead of net 0 (cloud audit C26). Additive: a cloud that
  reads the old fields still accepts the body.
- **`semlith cloud push` says what it leaves out.** Every tracked file the
  walk does not take — `.github/`, dotfiles, ignored or generated paths — is
  listed with why, and a refused push names a file this push kept back as kept
  back instead of "not in the folder" (C15, C23). The portal's push toast
  counts both.
- **`--out` takes a folder.** `semlith report --out ./reports/` and `semlith
  cloud report --out ./reports/` make the folder when missing and name the
  file written; `semlith cloud report --format markdown` is `md` (C30).
- **`semlith_files` says the total first**: a capped list starts with how
  many of how many files it shows (C62).

### Security

- **SK30, DNS rebinding in `semlith_add`**: confirmed closed since 0.41.0's
  resolver (the address connected to is the address checked) and pinned by a
  test with a name that answers public, then loopback. **SK31** (report CSV
  formula cells, keyed redaction digest) and **SK32** (a tree file swapped for
  a symlink is never followed by read or by the sweep) are pinned by tests
  named for them.
- **zip 9.0.4** for RUSTSEC-2026-0369 (`ZipStreamReader::extract`, which
  semlith never calls). It brings `nix` on macOS and the BSDs.

### Changed

- Dependencies: fastembed 7.1.1, serde_json 1.0.154, sha2 0.11.1,
  tree-sitter 0.27.1 and tree-sitter-erlang 0.21.0.

## [0.42.0] - 2026-10-17

### Added

- **Many agents, one consistent store.** Forwarded MCP calls take a free
  reader from a pool of two to four (half the cores) instead of queueing
  behind one lock, and every reader shares one copy of each store's vector
  index, one query session and one counting tokenizer: four agents searching
  one store took 88.7 ms at once against 243.3 ms one after another, and the
  daemon's resident memory did not grow (397 MB before, 381 MB after).
- **A run is answered from before it until it commits.** A run over files a
  store already holds pins every reader's SQLite snapshot before its first
  write and releases it when the run commits or is undone, so search, exact,
  symbol, neighbors, impact and read answer from one committed generation;
  on 0.41.0 one exact search answered 86 files old and 64 new. A first import
  stays progressive. The WAL keeps the run's pages until the commit.
- **MCP 2026-07-28 clients are named.** Claude Code 2.1.299 sends no
  `initialize` and no session: its name and version are read from
  `params._meta` on every request (the User-Agent when that is absent), and a
  stateless client's conversation is one client, version and transport until
  it has been quiet for 30 minutes, not one shared "anonymous" session.
  `server/discover` answers on a daemon with no store open.
- **Chain v2.** Rows written from 0.42.0 hash `query_id`, the client's version
  and the whole-file basis as well, seal the usage and sync columns when they
  are filled, and record a keyed head, so rewriting every query id or deleting
  the newest row fails `--verify` (both verified on 0.41.0). v1 and 0.14.0 rows
  keep verifying. A binary older than 0.42.0 reports the first v2 row as the
  break.
- **The watcher wakes the embedding lanes on the first change**, before the
  change is debounced, and keeps them loaded for ten minutes after the last
  one, so a save is not charged the Neural Engine worker's cold start.

### Changed

- **Break, 2026-10-16: the whole-file side of a saving is what reading the
  file costs.** A PDF, an Office or OpenDocument file, an EPUB, mail, a
  notebook or HTML is counted as the text the store holds for it, by the same
  counter as the excerpt; an image holds no text and is counted as none; plain
  text keeps its bytes over four. An arXiv PDF of 2,215,244 bytes and 45,849
  characters had been credited 553,811 tokens. Rows already written keep their
  numbers; `retrievals.whole_basis` says `text` on every row from 0.42.0, and
  the Ledger's Tier column says which basis a row used. Published savings for
  document stores fall.
- **One aggregation behind every figure.** `ledger::figures` is what
  `/api/ledger`, the Ledger page, Home, the store cards, `semlith ledger`,
  `semlith stats`, the reports and `semlith_report` print. Refunds, notes,
  refusals and accept or revoke rows are no query, no coverage, no zero hit
  and no gap; a search several stores answered is one retrieval; clients are
  the union; sessions are conversations, not conversations times stores; net
  tokens are summed without a clamp; p50 and p95 are over retrievals that
  measured work (the audit's report said 724 ms where the rows said ~67 ms).
  The portal's and the CLI's own retrievals are recorded and kept out of the
  agents' saving.
- `semlith_read`, `semlith_pattern`, `semlith_impact` and `semlith_trace` are
  recorded with what they returned, from MCP, the CLI and the portal; a graph
  answer is one row, in the store that answered.
- The tool-list cost is one count, bytes over four: the gate in
  `tests/retrieval.rs` and the Agents page print the same number.
- **Every report looks like Semlith, in every format.** The five reports are one
  typed structure drawn by five renderers to the reports-v1 design: HTML with the
  portal's own tokens, IBM Plex and logos embedded (no script, no URL), light and
  dark, A4 print and a 390 px layout; a PDF typeset natively with IBM Plex
  embedded as a subset, full Unicode (`Résumé café 東京` comes back out of the
  text layer exactly; CJK glyphs come from the system's fonts), page x of y, the
  ledger head, bookmarks, metadata and tags; Markdown for a PR body. Two
  dependencies are new, for the PDF only: `subsetter` (typst's, without default
  features) and `ttf-parser` (already in the tree under lopdf), with five IBM
  Plex TrueType subsets of about 26 KB each. The macOS arm64 release binary grew
  from 127,745,888 to 128,906,832 bytes (+1,160,944, +0.9 %).
- **Break: CSV and JSON are data.** CSV is one file per table, numbers
  unformatted, saved as a zip (`--table` prints one); JSON is the schema
  `semlith.report/2` with typed figures (value, unit, currency, over, display),
  documented in docs/portal.md.
- **Break: one default window, and it applies to every figure.** Reports open at
  30 days on the CLI, the portal, `semlith_report` and schedules alike, and a
  windowed savings report narrows whole, excerpt, refunds, zero-hit and latency
  too, so Whole less Excerpt is Net; the access audit counts each row by its own
  time, not by its session's last.
- **Break: a schedule replaces one file in place** (`semlith-savings-week.md`)
  instead of writing a dated file per run, and keeps every option it was given:
  `schedule add` takes `--redact` and `--excerpts`, and the portal sends them.
- Numbers in reports print `736,397`, as the portal does, through one formatter.
- The change brief counts every file it re-read (no per-store cap of 200), does
  not call a first index a re-read, and carries the blast radius of the changed
  definitions from the impact walk; paths print relative to the store's root.
- The Reports page previews the rendered HTML in a sandboxed frame under a
  report-only policy; Copy stays Markdown. Its command uses `--scope` and only the
  flags a report reads; "Attach the excerpts" is "Attach the per-retrieval rows"
  and says it attaches counts, not lines. The Schedules card names the real
  schedules file and says any cadence (a 60 s schedule read "every 0 h").
- `semlith_report` takes `window`, `scope`, `redact`, `excerpts` and `table`.

**The settled share drops, and that is the honest number.** Untyped method
calls are ambiguous now rather than guessed, so `semlith stats` and the health
report settle fewer call edges: ripgrep 36 % to 31 % (resolved 1,827 to 1,652,
ambiguous 3,917 to 4,283), flask 64 % to 39 % (resolved 758 to 289, ambiguous
672 to 1,166), cobra 85 % to 88 %. Stores keep their pre-0.42.0 hints, without
the receiver mark, until their files are re-indexed.

### Fixed

- Clocks: a row is printed with the UTC offset in force when it was written,
  `semlith ledger` prints the date on rows older than today, and the portal
  pairs the local date with the local time (an IST row at 03:00 on 10-10 read
  "10-09 03:00").
- A run's card, history and log events give the work's own time, not the time
  the wizard sat on its Review page (41 s of work read "done in 1m 31s"); a
  time left that had counted down to a second rises again when the rate falls;
  the CLI prints the last twenty seconds' chunks/s; a catch-up that found
  nothing to embed no longer leaves the store's last run reading "0 / 233
  chunks".
- `cloud status` and the portal say when the cloud last checked a source
  ("checked 14 h ago"), floored the same way, never "behind" for an index at
  the branch head.
- `semlith refused --store X` lists X only with a daemon running;
  `semlith prices` lists its table.
- The portal prints the daemon's real store home, the Privacy page lists files
  `semlith add` fetched, a registration that cannot reach this daemon is not
  counted as registered, Review lists every dotfile the hidden rule skipped,
  and an encrypted document or an archive past the 32 MiB budget says so
  rather than "no text layer".
- A Neural Engine worker waiting on the Core ML compile lock leaves when the
  process that started it has gone. One compile wedged inside Core ML held the
  lock for minutes, and every daemon killed meanwhile left a worker waiting
  behind it for good. The worker's protocol number moves to 4, so the first
  Neural Engine run after upgrading compiles its models once more.
- A Core ML worker removes only earlier protocols' worker copies, never a
  later one's. With two versions on one machine (a 0.41.0 daemon beside a
  0.42.0 CLI) each removed the other's, and the newer one compiled every Neural
  Engine model again, about four minutes on the M1, on every run. A 0.41.0
  binary still removes 0.42.0's copy, so that pairing recompiles until the
  daemon is upgraded too.
- A file whose first 8 KiB is mostly invalid UTF-8 or control characters is
  refused as binary with the share in its reason (ripgrep's `sherlock.br`, a
  Brotli file with no NUL, became one chunk of U+FFFD). Latin-1 prose is still
  read.


From the graph ground-truth pass of the 2026-10-14 audit (G1-G11 and the gaps
list), each with a test on a cut-down copy of the file the audit read.

**No call edge claims a call that does not exist (G1).** ripgrep's
`.build_parallel().run(||` was "resolved" to the free function `main::run`
because that `run` sat in the calling file, which gave `path files_parallel
search_parallel` a two-hop chain and `trace` a "supporting fact" at main.rs:301;
`clone`, `clear` and `unwrap` resolved to unrelated methods. A call through a
receiver is now marked in `edges.hint` (a leading `.`), is never settled on a
free function or a module, and is settled at all only on a method of the
receiver's stated type (a declared Rust binding or field, or `self`'s class).
A receiver nothing types leaves the edge `ambiguous`, so path and trace do not
cross it. A call never means a module either (`mod search;` beside `fn search`
tied every `search(...)`), a module path such as `flask.Flask` outranks the
calling file's namesake unless it names that file, and a folder the caller and
the candidate share names neither (72 of flask's `flask.Flask(...)` calls were
settled on a test's subclass).

**Missed callers and mislabelled edges (G2, G3, G8).** `crate::search_parallel(...)`
(and `self::`, `super::`) calls are captured; helpers.py's `make_response`
calling `current_app.make_response(args)` is no longer dropped as recursion. A
file's `defines` edges stay on the file's module when a function shares its
name (`main.rs`, `fn main`), and a structural edge reads "defined on line N",
never "call at line N". `neighbors` keeps an unsettled caller `ambiguous`, as
`impact` does, instead of rewording it `inferred`.

**Python owners and alias spans (G4, G5).** A top-level class is owned by its
module, never by a neighbouring import alias (`BaseResponse::Flask`,
`t::Config`, `ft::Blueprint`), and an alias row is its import line
(`__init__.py:2`, not `1-40` for a 39-line file). A Go `const ( ... )` block
gives each name its own line too, rather than the whole block qualified by a
sibling.

**Setext Markdown headings (G6).** A line underlined with `===` or `---` is a
heading for the chunk cuts, the heading path and the graph: ripgrep's
CHANGELOG has 42 heading symbols with spans inside the file (they were all
`1-1871`), and `files --tree` prints "42 headings" for a document instead of
"0 symbols".

**`symbol` counts and orders (G7, G9, G10, G11).** "N definitions of this name"
is the real total and says how many are shown (`run -k 3`: "52 definitions of
this name, 3 shown"); code definitions are listed before headings, keys and
selectors, so `symbol run` leads with ripgrep's six Rust `run`s, not twenty YAML
`run:` keys. Several names at once give the rows each name gives alone,
headings included, and name the ones with no definition. In `--json` an edge
end has one `kind` (the edge's) and the symbol's kind as `symbol_kind`.

**"Called and not found" is code the corpus does not hold.** The language's
builtins and standard library (Go, Rust, Python, JavaScript, TypeScript) and
relative imports are left out: cobra's list was `Errorf` 198, `len`, `append`,
`os`. `store::builtin_targets` counts what was left out.

From the same audit's search, read and brief pass (G12-G16, F13, F21), each with
a test in `tests/fidelity.rs` or `tests/cloud.rs` on copies of the files the
audit asked about (`tests/fixtures/fidelity/`).

**Asking for fewer results only cuts the answer (G12).** Every list was searched
`4 * k` deep, so ripgrep's "how does ripgrep detect binary files" scored
GUIDE.md 723-736 at 0.077 with `-k 5` and 0.089 with `-k 8`, and 754-765 was
third at `-k 5` and gone at `-k 3`. Lists are now searched and fused 32 deep
whatever `k` is, then cut; a `k` above 32 widens the pool.

**A question about code is answered with code (G13).** A picture that cleared
CLIP's floor was weighted as three lists, and a screenshot of text clears it
for almost any sentence: flask's "register a blueprint url prefix" opened with
two tutorial PNGs at 0.231 and 0.214 above every chunk (0.088 at best), and
brief led with `debugger.png:0-0`. The image list is now asked only for a
query that describes something seen — a picture word, a colour or a shape —
and holds only images at or above the floor, weighted as the two lists a chunk
can be found by (the graph list that made it three left in 0.36.0). CLIP reads
the words in a screenshot, so no cosine could tell "how does flask dispatch a
request to a view" (flaskr_index.png, 0.355) from "a green triangle" (the
triangle, 0.359). "where does flask register a blueprint" now has
`Flask.register_blueprint` (sansio/app.py:569) fifth, where the audit found it
outside the first eight. The image class still finds 7 of 8 pictures at k=1, 3
and 8. No surface prints an image's span as `0-0`.

**`read` prints every line of its range (G14).** A chunk that ends on a blank
line ends in a newline, and both the stitching and the CLI split with
`lines()`, which drops it: `read main.rs:8-10` printed two lines of three and
`read main.rs:6`, a blank line, printed nothing.

**brief spends its budget in the order its help states and names every drop
(G15, G16).** The top locator and the text span's locator come first, then that
definition's edges one by one, then the other locators, then text — none once
an edge is left out. Locators were counted with their absolute path, so eight
of them took a 600-token budget and the edges were dropped. `-- dropped:`
names locators, edges, symbols' edges and spans' text (`-b 150` dropped five
locators and printed nothing after the colon). The edges are those of the
definition the span sits in, by its owner: `View.dispatch_request` no longer
lists `MethodView`, which holds a `dispatch_request` of its own, as a caller.
A row prints once, and a span without text names the span that has it rather
than saying "(text: top span only)" under spans whose text was another's.

**Markup is read and searched as written (F13).** `.html` and `.htm` were stored
tag-stripped in every store, so flask's Jinja template `create.html` lost its
`<form>` and `<input name="title" value="{{ request.form['title'] }}">`:
`read create.html:8-12` printed text that is not in the file and
`search --exact "request.form\[.title.\]"` found 7 of grep's 9 lines. Outside a
store whose `kind` or `lean` is `docs` (and a page `semlith add` fetched),
markup is now stored as written and chunked as text; those two extensions are
the only ones a reader ever stripped. A store re-reads its markup files, and
only those, on its next full pass. The extracted reading's emptied lines are
empty rather than runs of spaces.

**A local store and its remote mirror answer once (F21).** With a local checkout
and its copy in Semlith Cloud, every search printed each hit twice and an exact
search printed both blocks ("16 matching lines in 965 files", then "16 in 337").
A remote hit naming the same span of the same repository is merged into the
local one — the fresher kept, the other named in `agreed` — and a forwarded
exact or symbol answer whose rows the local answer holds is one line saying
it agreed. Two local stores over one checkout merge the same way.

### Security

- A redacted report's query digest is keyed with a per-machine salt
  (`~/.semlith/report.salt`); the unkeyed digest could be reversed by hashing a
  corpus's own symbol names.

**What a code store holds of an HTML file.** It is the file as written, so a
page with a credential-shaped string in a `<script>` is now refused or listed
for review in such a store, as the same line in a `.js` file always was. A docs
store keeps the text a browser shows. The retrieval harness reads the same with
markup as written, fusion at a fixed depth and the image gate: development set
hit@1 58/77 (75%), hit@3 61/77 (79%), hit@8 69/77 (89%) before (three runs)
and after (six), no spread; sealed 25/30 (83%), 27/30 (90%), 29/30 (96%)
before and after; wrong-yes 0; median bytes per answer 1,570 to 1,574 (dev)
and 1,611 to 1,610 (sealed); the image class 7 of 8 at k=1, 3 and 8 before and
after.

## [0.41.0] - 2026-10-15

### Security

From the security audit of 0.39.0 (2026-10-14): every Low and Info finding,
S12 to S25, each closed with a test in `tests/security.rs` that failed on the
v0.40.0 binary first where the finding can be tested from outside, and the
gate that keeps them closed.

**`.git` and credential folders stay out, wherever they are (S12).** A
repository whose `.gitignore` said `!.git/` had `.git/config`, and the token
in its remote, indexed. `.git`, `.ssh`, `.aws`, `.gnupg`, `.kube`,
`.config/gh`, `.config/gcloud`, `.azure`, `.docker` and the other credential
folders are now refused wherever they sit, not only under the home, and no
ignore file can whitelist them back. Other dotfiles a `.gitignore` whitelists,
such as `.github`, are indexed as before.

**Every read of a file's bytes refuses a link (S13).** The scan before a
review, accepting a refused file, `semlith cloud push` and the portal's image
view still followed a symbolic link or blocked on a FIFO; they open the file
the way indexing has since 0.40.0, and cap the read.

**The session token is never in a log file (S14).** Under launchd, every
service start appended the portal URL with its token to `daemon.log`, which
was world-readable. A daemon the login service starts prints the URL without the
token, an existing log is scrubbed of old ones on the next start, and the log
is created `0600`. `semlith start` prints the whole URL of a running daemon.

**Model files are checked before they are loaded (S15).** CLIP's files are
verified against their pinned digests before ONNX Runtime opens them, and an
installed accelerator pack's files are checked against the manifest recorded
when it was unpacked on every load, so a library swapped in the cache is
fetched again rather than loaded.

**Exports cannot run anything (S16).** A CSV cell starting with `=`, `+`, `-`,
`@`, a tab or a carriage return is prefixed with `'`, so an agent's query of
`=HYPERLINK(...)` opens as text; a Markdown export escapes HTML, pipes and
backticks. Reports and the portal's ledger export alike.

**Paths are quoted for where they are written (S17).** The binary path in a
hook command, a client's JSON or TOML, a shell registration command, the
Windows logon task and the systemd unit is spelled for that context, so a home
with a space, a quote or a `$` in it works; PowerShell's typographic quotes
are escaped.

**One file costs seconds, not CPU-minutes (S18).** The secret scan and the
symbol graph were quadratic in the matches and definitions of a file; a planted
8 MiB file now takes under 5 s for each. `semlith_pattern` and exact search
stop after 10 s and say they were cut short.

**Developer overrides are not in the release binary (S20).**
`SEMLITH_ADD_ORIGIN`, `SEMLITH_PACK_*` and `SEMLITH_SERVICE_DIR` are read only
by a debug build or one built with the `dev-overrides` feature.
`SEMLITH_ADD_ALLOW_PRIVATE` stays, documented, and `doctor` reports it.

**A search can stay on this machine, and the Privacy page says when it does
not (S21).** A search naming no store asks every connected cloud org, which
the Privacy page and SECURITY.md said happened only for a search naming a
remote store. Both say so now, and `semlith search --local`, `local: true` on
`semlith_search` and the Search page's *This machine only* keep one search
here.

**`add` connects to the address it checked (S22).** The private-address check
resolved the name, and the connection resolved it again. The connection now
uses the checked addresses; NAT64, 6to4, IPv4-compatible and Teredo addresses
count as what they carry; a URL with credentials in it is refused; IPv6
literals parse.

**Small surface issues (S23).** A request repeating `Host`, `Origin`,
`Sec-Fetch-Site`, `Content-Type`, `Content-Length`, `Semlith-Token` or
`Authorization` is refused with 400. A missing store answers 404 and an unknown
report kind 400, not 500, and a 403 says `Forbidden`. `semlith_index` refuses a
path outside the home and the stores' roots before it looks at the disk, so its
answer no longer says whether the path exists. `max_tokens` and `limit` are
clamped. A replay session id is checked before it becomes a path, and a
scheduled report is written new, `0600`, and renamed into place.

**Store hygiene (S24).** Every file semlith creates is owner-only (a `077`
umask), WAL files, `exact.f32`, `index.lock` and logs included. A store kept
outside the store home has its `daemon.json` under `~/.semlith/run/`, and one
an older daemon left beside it is removed. Such a store is put through SQLite's
quick check the first time it is opened, before anything writes, and read with
cell-size checks. The ledger's hash chain is keyed with a per-store
`ledger.key`; rows written before verify under the old formula. Path filters
lowercase in ASCII, as SQLite does, and the file tree matches roots by whole
path components.

**SECURITY.md says what is true (S25).** Its three inaccurate claims are
corrected, the ONNX Runtime download is named for every build that makes it,
and `/api/about`'s pid and paths are documented as the owner's.

**The gate that stays (S19).** `cargo deny` (advisories, licences, sources)
runs beside `cargo audit` on every push; `deny.toml` holds the licence list and
the two unmaintained crates with no maintained replacement, dated. The release
workflow passes the tag through the environment rather than into the script,
native-smoke installs a pinned Claude Code without the API key in that step,
and `install.sh`'s wget path refuses anything but https and sets a TLS floor.
Releases go to crates.io through Trusted Publishing. `cargo-fuzz` targets for
the HTTP head, the chunkers and every format reader run weekly for an hour
each (`fuzz/`, `.github/workflows/fuzz.yml`).

### Fixed

**Three parser inputs found by the new fuzzers.** A Markdown line of `>`
runs separated by NUL bytes passed the 128-level nesting cap and aborted
tree-sitter-md, the S01 abort by another route; the cap now counts past
control characters. Seven bytes of Markdown, a digit at a list-marker position
followed by a character past U+00FF, made tree-sitter-md's scanner call
`isdigit` on the code point, which glibc answers from a table with no bounds
check: an out-of-bounds read that faulted on Linux. tree-sitter-bash does the
same after `{` or `..`. The text those two grammars parse now has such a
character replaced byte for byte, so offsets, lines and names are unchanged. A
PDF whose page is its own `/Parent` sent pdf-extract round the chain forever;
such a page tree is now refused before it is read. Indexing met all three in
the parse worker, which kept the daemon up; `semlith_pattern` parsed stored
text in the daemon, and now parses it in the worker too. Every input is kept
as a fuzz seed.

**The review list no longer fills with build churn.** A watched tree's npm,
cargo and git temp files under `node_modules`, `dist`, `target` and `.git`
were created and deleted between events, and every deletion reached the
indexer, which recorded a refusal and could put a review card up, such as
`node_modules/.bin/esbuild`. A deletion of something the store never held is
dropped, a full run prunes refusals below folders the walk no longer enters,
and the generated-folder list covers more build output (`.astro`, `.vite`,
`.output`, `.vercel`, `.pnpm-store`, `storybook-static`, and `dist`, `build`
and `out` beside a Vite, Astro or Next config).

**The Linux login service serves.** The systemd unit ran the binary without
`start`, so it printed its usage and restarted every two seconds; `doctor`
names a unit written that way.

**Renaming or deleting a store on Windows.** The writer released the store's
lock after it said it had stopped, so a rename or delete that followed found
the file open and failed. A run's plan opening a reader beside a new store's
writer could stop the writer for good on SQLite's transient locking-protocol
error; the writer retries it, and a writer that does stop fails the runs it
leaves queued with its reason instead of leaving them queued. The new-store
wizard leaves even when a clean-up request fails.

## [0.40.0] - 2026-10-15

### Security

From the security audit of 0.39.0 (2026-10-14): one High and eight Medium
findings, each closed with a test in `tests/security.rs` that failed on the
v0.39.0 binary first.

**A file can no longer crash semlith (S01, High).** A 606-byte Markdown file
of nested blockquotes aborted the process through a C assertion in
tree-sitter-md's external scanner (`parser.c:409`, `length <= 1024`), which
no `catch_unwind` can catch; tree-sitter-yaml has the same assertion, and
nested lists and block sequences reach it too. Under launchd or systemd the
daemon then crash-looped for as long as the file sat in a watched folder.
Every reader of a file's own bytes - the grammars, PDF, Office, mail,
notebooks, an image decode check - now runs in a parse worker,
`semlith __parse-worker`, pooled, with a deadline and a memory limit. A crash
costs one worker; the file is refused with the reason (new class `crashed`,
in `semlith refused`, the portal's Decisions as *parser crashed* with *Try
again*, and `doctor`), and a per-store poison journal keeps that version of
the file refused across restarts. Markdown and YAML get at most 128 levels of
nesting (both abort at about 260, measured), past which a file keeps its text
and loses its outline.

**Agent keys are read-only by default (S03).** `tools/call` answered tools
`tools/list` hid, so any key could add, index and forget. A key now carries a
scope: `read` (the default, and what every existing key becomes) may call
only the read tools; write tools answer a refusal naming the fix and leave a
ledger row. `semlith key --scope write`, or the Agents page's *Allow writes*,
grants them. The same rule holds over `/mcp`, the stdio proxy and a local
`semlith mcp`; the portal keeps the owner's rights.

**One slow call no longer stalls every agent (S02).** `semlith_add`,
`semlith_index` and `semlith_forget` held the daemon's MCP lock for as long as
the writer took - a slow URL, a long run - and every other agent, then the
proxies' heartbeats, then the portal waited behind it. They are answered
outside that lock now, notifications before any lock, a forwarded index says
after the index budget that its run goes on in the background, and the add
and prices fetches have connect and overall deadlines.

**read never serves what a link points at (S05, S13).** The stale-span
fallback re-read a file with `std::fs::read`, so a file swapped for a symbolic
link after indexing served its target. Files are opened once without
following a link and without blocking on a FIFO, checked to be regular on the
handle, and read through a cap, for indexing and for the fallback; a path that
no longer resolves to itself is reported as replaced and not read.

**cloud login opens only the host's own page (S04).** The server-sent
`verification_uri_complete` went to `cmd /C start` on Windows and `open` /
`xdg-open` elsewhere, unchecked. It is opened only when it is a plain URL on
the configured host, printed otherwise, through `rundll32` on Windows, and
every string the host sends is stripped of terminal control characters.

**A repository's config runs nothing (S07).** `git log` obeyed the indexed
repository's own `.git/config`, so `log.showSignature` and `gpg.program` could
run a program. Every git call ignores the system config and switches off
fsmonitor, hooks, gpg and signature display.

**llama-server's key is off the command line (S08).** It was in argv, where
`ps` shows it, and the port was picked, released and trusted on any `/health`
200. The key goes through `LLAMA_API_KEY`, the server binds a port itself and
is reached on the one its own startup line names, and native-smoke fails on a
key in any process's command line.

**Config rewrites keep modes and links (S09).** Rewriting a client config,
hook, rules or shell rc file replaced a symbolic link with a file and reset a
`0600` file to the umask default. One writer now writes through the link to
its target, keeps the exact mode, and creates new files `0600`.

**A refused secret leaves nothing behind (S10).** A file refused for a secret
it held after it was indexed had its rows deleted, but its keyword terms, its
`exact.f32` vectors and its vector-cache entries stayed. All three go in the
same run, FTS5 runs with secure delete, and the store is vacuumed.

**Releases are signed (S06).** `semlith upgrade` trusted a `SHA256SUMS`
fetched from the same release as the archive, so whoever could replace release
assets could replace both. Every archive and `SHA256SUMS` is now signed by the
release workflow with the project's ed25519 key (OpenSSH `SSHSIG`, as a
`.sig` beside each). `upgrade` verifies it with the key built into the binary
before anything is written; `install.sh` and `install.ps1` verify it with
`ssh-keygen -Y verify` before the checksum; all three fail closed. `semlith
--version` names the key on a second line. **Break:** the new installers and
`upgrade` cannot install v0.39.0 or earlier, which are unsigned.

**Idle sockets no longer lock anyone out (S11).** Thirty-two connections that
sent nothing filled every slot and the next request, the token holder's
included, got 503. The request head is read on its connection's own thread,
with a 10 s deadline and a 16 KiB cap (408, 431), and idle connections are
capped at eight per address and 48 in all, the oldest silent one closed first.

**cargo audit on every push.** A new CI job checks the dependency tree
against the RustSec database. rustls moves to 0.23.46 for
RUSTSEC-2026-0346 to 0349, published after the audit.

### Fixed

**Three index-time races.** A file deleted after its read and before its rows
landed stayed in the store as a ghost path; it is evicted when the run ends.
Stopping a run dropped every event queued behind it under its roots,
deletions included; deletions are now applied. An edit that kept the size and
landed between a file's read and its row's write read as fresh, because
freshness compared the mtime with the insert time; the mtime the read saw is
kept (`files.read_mtime`, additive) and must match.

**Decisions shows a retried file's outcome without a reload.** The page
refreshes the refusals when a run ends.

## [0.39.0] - 2026-10-13

### Changed

**A first import commits less (#210).** The writer commits a window's rows
before it hands their ids to the embed stage, and on a first import through
a fast lane those commits were the largest part of the write: 87 to 98 s of a
437 s vscode run through a remote GPU, each a WAL write, often a checkpoint,
and a keyword-index flush. While a store's first import runs - from the pass
that finds it empty to the pass that ends with nothing pending, so an import
run in slices is one import - the writer hands over windows of 1024 chunks
rather than 256, commits rows between files every 2 s rather than every
250 ms, and holds FTS5's automerge at 0. The rule that a window never goes
out carrying a row that could still roll back stands. The automerge setting
is put back exactly as it was when the pass ends, however it ends, and at
the start of the next write if a crash came between. Later passes are
unchanged.

Measured on the M1, a first import of vscode (353,398 chunks) on the Neural
Engine lane, three runs each, alternating with 0.38.1: commit 39.8 s to
26.8 s and the whole write 79.1 s to 68.3 s (medians), peak memory 601 MB to
637 MB, and identical stores - chunks, vectors, files, symbols and edges.
That run is bound by the embedder (about 2,000 s), so its total does not
move; the saving shows where the writer was the bound. Through the remote
lane to a confidential G4, the same import went from 926.8 to 1,141.5
chunks a second (381 s to 310 s, medians of three), commit from 35.9 s to
18.3 s and the whole write from 76.0 s to 51.9 s. The writer is no longer
what that run waits on: two thirds of it is waiting on the GPU, which embeds
at about 1,200 chunks a second.

**Store format 5: turbovec 1.1 (#219).** The vector index moves from
turbovec 1.0.0 to 1.1.2, whose files are its format v8. 1.1 reads the v7
files earlier versions wrote as they are and writes a file back as v8 the
next time it saves it, so a store moves shard by shard with no migration and
no re-embed. The first write by 0.39.0 to a format-4 store records format 5,
and a semlith before 0.39.0 then refuses the store with its usual "upgrade
semlith" message instead of failing on the first v8 shard it loads.
**The upgrade is one way**: rolling back means restoring the store from
before the upgrade, or re-indexing under the older binary. The vector cache
keys on the chunking rule rather than the store format, so cached embeddings
carry over.

### Fixed

**The credential-scan test no longer fails on an unlucky draw (#222).** Its
generic fixture was twenty random characters, and about three draws in a
hundred thousand were ones the generic rule rightly lets through - all
upper-case and digits, which reads as a variable name, or below its entropy
floor. The fixture now draws again until the value is one the rule is meant
to catch, and a test checks ten thousand draws.

## [0.38.1] - 2026-10-12

### Fixed

**A cached vector made on another lane is used.** An index run looked up only
the variants its own lanes make, then the CPU's, so a vector a remote GPU
worker embedded (fp16-cuda) was never found by a run on a machine without
that lane - Semlith Cloud's CPU runs and impact checks embedded again what its
GPU worker had already embedded (semlith-cloud #54). A run now tries every
lane's variant after its own; a miss costs a few more point lookups in the
cache, against an embed of milliseconds.

### Dependencies

tree-sitter-haskell 0.24.1, tree-sitter-php 0.25.1, tree-sitter-graphql 0.3.0
and the patch-update group (#221).

## [0.38.0] - 2026-10-10

### The public scorecard

**`bench/scorecard/` reproduces every published number.** One entry point per
benchmark, each printing its table and the command that produced it, every
figure the median of three runs with its spread: SWE-bench Lite and Verified
retrieval (each instance indexed at its own base commit), CodeRAG-Bench on its
canonical corpora, a seeded sample of RepoBench-R's test split, nine competitor
tools on a seeded 20 of SWE-bench Lite, an agent round with Opus and Haiku, and the savings in
the ledger's real sessions. Data, clones and stores live under
`~/semlith-bench/scorecard`, never in the repository, and nothing under
`bench/` is in the crate.

### Documentation

**The README and the documentation are rewritten to the point.** The README is
a front page — what semlith is, install, quick start, agents, the portal, the
benchmarks and the numbers — at 440 lines, down from 740, with the reference
material it carried moved to `docs/`. **The benchmarks are charts**: the README
shows the headline charts and a short table, and the scorecard page
(`bench/scorecard/README.md`) carries every chart, every table and every
command; `bench/scorecard/charts.py` draws the charts from those tables, light
and dark, in the portal's type and colours. `docs/portal.md`, `docs/architecture.md`,
`docs/compatibility.md`, `docs/performance.md`, `docs/models.md`,
`docs/security.md`, `CONTRIBUTING.md` and `SECURITY.md` keep every fact and lose
the release-by-release narration; sections that no longer matched the code were
corrected (search has no graph list, the current embedding batches, session
replay on by default, the full list of downloads, commands and tools).
**Screenshots of every portal page**, light and dark, taken from a clean install
indexing BurntSushi/ripgrep with real Claude Code sessions in the ledger, live
in `docs/images/` (outside the crate).

### Fixed

- **A long query no longer puts a screenshot first.** CLIP reads 77 tokens, so
  an issue or a pasted paragraph was compared to the store's images by its
  opening words alone, and a screenshot of text matches the opening of almost
  any technical prose: on the scorecard's SWE-bench walk a documentation image
  came first for 57 of 102 Django and Astropy issues, above the code they were
  about. A query CLIP has to cut short no longer counts as a confident image
  match; its images still rank, as weak candidates.
- **A file emptied on disk is evicted from the store.** The index pass skipped an
  empty file without removing what it used to hold, so its old chunks went on
  answering searches for text no longer on disk; the same held for a file that
  grew past the size cap or became unreadable. Found by the scorecard's
  base-commit check on the SWE-bench walk, where a commit emptied two astropy
  files.
- **A scope's first search no longer pays the whole filter resolution each time
  the scope changes (#183).** A store kept one resolved filter, so an agent
  moving between two repositories resolved each again on every call; it keeps
  the eight most recent now. Allowlists are sorted once when built, so a sharded
  index takes each shard's ids by binary search instead of testing every id
  against every shard. A scope with a literal directory in front, `<root>/**`,
  is a range of a new index on the lowered path rather than a GLOB over every
  path; the index is added on open and older binaries ignore it.
- **A failed accelerator lane is tried again (#188).** One failed start of the
  Neural Engine worker left the daemon embedding on the CPU, about a tenth of the
  speed, until it was restarted — switching the lane off and on from the terminal
  never reached it, and nothing was written to its log. A failed lane is tried
  again on the first run ten minutes later, and the failure goes to the log.
- **A live secret that opens on `FAKE` by chance is no longer a dummy.** A
  marker of four or five letters at the edge of a segment counted even when
  the rest of the segment was a generator's output, so about one live Slack
  token in 3.7 million was read as a placeholder and indexed; the scanner's
  randomized test failed on it about one run in 700. The marker now counts
  only when the rest of the segment is a word, one case, or digits:
  `FAKEtokenvalue` and `1234-fake-token` are still dummies.

- **A search hit is named for the definition it is mostly about.** A chunk
  that was most of one function and the first lines of the next was labelled
  with the next one: on ripgrep, `examples/walk.rs` 25-53, the body of `main`,
  read `class DirEntry`, and a brief expanded around the wrong symbol. The
  label is set after ranking, so no result moves.
- **The run card's drain line counts down.** "Finishing embeddings in flight —
  N chunks still embedding" kept the count from the moment the phase began; it
  now reads the run's live backlog, matching the chunks figure beside it.
- **Home tells agents apart from the portal.** The Agents connected tile named
  the portal or the terminal as the last agent to ask, and Needs attention said
  no agent was connected while one was, whenever no client was registered.
- **A report saved after midnight is named for the right day.** The file name
  took the UTC date while the report's own Generated line gave the local one.
- **`semlith accel --help`** no longer calls the Neural Engine experimental.
- **A test no longer deletes the login service.** The service-removal test
  treated a booted-out service as not installed and removed the real plist from
  `~/Library/LaunchAgents`; a definition on disk now counts as installed.

## [0.37.0] - 2026-10-09

The Semlith Cloud client leaves release candidate. Everything rc.1 to rc.7
carried ships here; the sections below them say what each added. Nothing changes
for anybody who never signs in: with no `~/.semlith/cloud.json` the binary makes
no connection to Semlith Cloud at all.

### In this release, from rc.1 to rc.7

- **Semlith Cloud, from this machine** (rc.1): `semlith cloud login`, `connect`,
  `status`, `push`, `sync`, `report` and `replay`; an organisation's stores
  listed beside the local ones with a `remote` badge and answered in one ranked
  list with them; ledger sync per store, off by default and never the query
  text; the portal's Cloud page.
- Images indexed by their bytes, not their extension (rc.2).
- A vector cache a library caller can give a store of its own (rc.3).
- An index run that tells the truth about itself everywhere it is shown; the
  image lane on a thread of its own; checkpoints that no longer drain the
  lanes; WebGPU on NVIDIA checked against its Vulkan driver (rc.4).
- A CPU cap, 0-100 % of semlith's own process (`SEMLITH_CPU_CAP`, the Limits
  card, in steps of 5); the CPU lane always on; lanes this machine's hardware
  cannot run refused at the switch (rc.6, rc.7).

### Removed

- **The `remote` lane and `semlith worker`** (added in rc.5) are no longer in
  the binary. `semlith accel on remote` is refused as an unknown lane, the
  `--endpoint`, `--token-file` and `--policy` options are gone, and
  `settings.json`'s `remote` object is ignored. A program that embeds the
  library and runs a worker of its own registers it with `accel::set_remote`
  (an `accel::Remote` opens the channel the lane frames batches over); without
  one the lane is not listed, checked, switched or used.
- `ledger::measure`, which had no caller in the binary.
- The direct `rustls`, `rcgen`, `ring` and `base64` dependencies, which only the
  remote lane used.

### Changed

- The published crate carries the source, the tree-sitter queries, the files
  the binary compiles in and the notices; tests, harnesses, docs and CI stay in
  the repository.

## [0.37.0-rc.7] - 2026-10-09

### Changed

- **The CPU cap steps by 5.** The Limits card's CPU cap stepper on
  Settings › Performance moves in steps of 5 % instead of 10, so 75 % can be
  reached. A value set off
  that grid (`SEMLITH_CPU_CAP=73`) snaps onto it at the first press.
  `SEMLITH_CPU_CAP` and `settings.json` still take any whole number 0-100.

## [0.37.0-rc.6] - 2026-10-08

### Added

- **A CPU cap.** `SEMLITH_CPU_CAP`, the Limits card's CPU cap row or
  `cpu_cap_percent` in `settings.json` sets the most of this machine's CPU
  semlith's own process may use while it indexes, from 0 to 100 % of every core.
  semlith reads its own CPU time and holds a rolling two-second window under the
  cap by pacing file preparation, the CPU lane, the image lane and the writer;
  while capped, it also keeps files prepared at once, CPU embedding threads and
  vector encoding inside the cap's share of the cores, so one batch cannot burst
  past it. 0 % pauses CPU work and the run card says so. Measured on an M1 with
  eight threads: 25 % and 50 % caps held 30 of 30 one-second samples under the
  cap plus five points. The Limits card and `semlith accel status` show what
  semlith is using now beside the cap.

### Changed

- **The CPU lane is always on.** `semlith accel off cpu` refuses, the switch is
  locked, and a saved "off" from an older release reads as on. The cap is the
  control instead. Its row says `active` only while it embeds.
- **The switches tell the truth.** Each lane reports what was saved and where
  its state came from beside what runs use, so a page draws the choice that was
  made and names an environment override. Which lanes can run is read from the
  machine's hardware: no usable GPU makes the GPU and llama.cpp lanes
  unavailable, no NVIDIA card and driver makes CUDA and TensorRT unavailable,
  and a non-Intel CPU makes OpenVINO unavailable. An unavailable or failed lane
  can be switched off but never on, and the refusal says why; switching a failed
  lane off clears the failure.

### Fixed

- **A first index through a remote GPU is 1.39x faster (#207).** When a file
  ran past the writer's 256-chunk window, its hand-over committed the window and
  nothing reopened the transaction, so every remaining row and the file's whole
  graph went to disk one autocommit at a time. The writer now keeps them in a
  transaction. microsoft/vscode (353,398 chunks) embedded through the remote
  lane: median of three 437 s against 606 s for rc.5 (808 against
  583 chunks a second), the write stage from about 400 s to 215 s (graph 185 to
  50 s, rows 97 to 15 s). The store is the same: files, chunks, keyword rows,
  symbols, edges and images match rc.5's counts. The writer's commit (about
  90 s) is now its largest part; #207 stays open for the rest of the way to 2x.
- `images` in `index -v`'s write parts now counts only the writer's work, not
  the image model's own thread.

## [0.37.0-rc.5] - 2026-10-07

### Added

- **A `remote` embedding lane, attested before anything is sent.** `semlith
  worker` serves a machine's CUDA or TensorRT lane over TLS 1.3 under a key it
  makes at start; the `remote` lane on another machine checks the worker's CPU
  and GPU attestation tokens against a policy (signature, issuer, claims, and a
  nonce bound to the worker's key, so a replay is refused) and only then sends
  token ids. Texts and vectors stay in the worker's memory. A worker that is
  refused, cannot prove what the policy asks, or goes away mid-run hands its
  batches back, and the run finishes on the local lanes with the store a run
  without it would have left. CUDA matched the local lane at cosine 1.0000
  through it, and a worker stopped mid-run left a complete store.
- The portal's lane row and `doctor --gpu` say where the remote lane points and
  what its attestation proved.
- People with their own NVIDIA GPU: the CUDA and TensorRT lanes documented and
  measured (both cosine 1.0000).

## [0.37.0-rc.4] - 2026-10-06

### Fixed

- **An index run tells the truth about itself, everywhere it is shown.** A manual
  walk of this release found the run view guessed at almost
  everything: Start sat on "Starting…" with nothing behind it, the stage pills
  were thresholds on the file count, the log only ever said "indexing", and
  time left swung from 22 h to 1 h 34 within six percent. Now:
  - The engine says every phase it enters — finding files, reading and
    chunking, starting a lane, embedding, loading the image model, finishing
    embeddings in flight, writing the index, finishing up — with a sentence
    and its timing, and the run card draws them as a timeline, each step held
    on screen long enough to read but never ahead of what happened. The log
    carries the same phase lines.
  - Progress is the work itself: files read, chunks embedded and images
    embedded, against an expected total the scan counts exactly and each file
    corrects as it is chunked. The bar only climbs and reaches 100 % only at
    the end.
  - Time left is that work over a smoothed rate, seeded by what this
    machine's lanes have managed (remembered per lane in `lane-rates.json`,
    first measured by embedding the known-answer fixture in batches). It moves
    at most a quarter in ten seconds, holds while a lane loads or the index is
    written, and follows the work when the work changes. The wizard's Index
    step estimates before Start, for the lanes ticked.
  - Start lands on the run view at once and shows each request it makes; a
    person's decisions are recorded with the run and applied as its first
    phase. A decision on hundreds of files in the store's Review tab is one
    request per hundred, with a progress line, and the files it lets in are
    indexed as a run of their own.
  - The scan before a review is a run that reports its walk, the files read,
    hashed and checked, and the rules, so the Review card follows it.
  - The wizard and the store's Runs tab draw the same run card.
  - Lanes stay loaded between a run's slices: on the walk the Neural Engine's
    worker went idle during each slice's drain and save, and every slice
    waited two minutes for it to load again.
  - `semlith index -v` prints the phases and the same figures.
  - A reviewed run counts its scan's whole total from its first second. It
    starts on the recently committed files while the walk finishes, and
    counted only those 48 until then, so the walk's run said "about 25 min"
    for an hour's work.
  - Every stage is on the run's log as its own lines (files read and chunked,
    embedding every two seconds with each lane's rate, each index save), and
    the whole log is kept beside the store: the run history shows every line
    of a finished run, paged by `/api/index/history/log`, where it had kept the
    last 200.
- A run no longer stops to drain at each checkpoint (#203). A checkpoint saves
  what has been embedded and records as indexed only the files whose every
  chunk has landed, and a long run gives the writer back to the watcher only
  when the watcher has changes or another job is queued. On a manual walk
  each 45-second slice had been followed by 10 to 12 minutes of "finishing
  embeddings in flight" on the CPU.
- Images are embedded on a thread of their own, so the text lanes keep
  embedding while the image model works; it had run on the writer and left the
  Neural Engine idle through a stretch of screenshots (#203).
- A run admitted behind another job on its store's writer can be taken out of
  the queue; the button said "nothing waiting in the queue".
- Time left counts the embedding alone. Files read stayed in its rate, and
  reading runs ahead of the lanes in bursts, so a 1,500-file run embedding at
  18 chunks/s with 6,000 chunks left said "about 3 min". A held phase (a lane
  starting, a save) is no longer sampled into the rate either: a Core ML first
  start of 135 s after an update had put it 110 % over for minutes. While a
  lane starts, the line counts its seconds.
- The images total counts images with the image model and, on a reviewed run,
  the plan's from the first second (it read 1 / 34, then 2 / 18, then 55 / 55);
  the drain's "still embedding" no longer counts the window being filled twice.
- A long run gives the writer to file changes in its folders every five
  minutes rather than every 45 seconds, since each hand-over drains the lanes;
  a queued job still waits at most 45 seconds.
- Creating or deleting a store no longer waits for a search or graph in
  progress to finish.
- A phase said again with nothing new is logged once; under a stage filter the
  log folds a phase line that repeats the last one shown.
- The run log has one reader per run, shared by every card that shows it: the
  wizard's rebuilt card added every line twice.
- A progress bar redrawn in place moves: the page patched its width as a style
  attribute, which the portal's content-security policy drops, so the bar kept
  its first width while its percentage climbed.
- The WebGPU lane on Linux refuses to start when Vulkan has only a software
  device, and names the hardware device it uses. The known-answer failure on
  NVIDIA (#197) was never NVIDIA: the rented containers it was measured on lack
  the graphics capability, so Dawn ran on llvmpipe on the CPU while the device
  still reported the card. On a real NVIDIA Vulkan driver the
  lane passes at a minimum cosine of 0.99997 and embeds 1,408 chunks/s, against
  CUDA's 2,784 on the same card. A worker lane that embeds the fixture at under
  2 chunks/s is also refused, as a backstop.
- A failed accelerator lane is tried again on the first run ten minutes after
  it failed, and the failure is written to the daemon's log. One transient
  load failure of the Neural Engine lane had left every run on the CPU until
  the daemon restarted (#188).
- A scoped search is no slower than an unscoped one on a large store: a
  `<repo>/**` scope is a range of a path index rather than a GLOB over every
  path, and the eight most recent resolved scopes are kept, so an agent moving
  between repositories does not resolve each one again (#183).
- A file that became empty, too large or unreadable is evicted, so its old
  chunks stop answering searches; an unusable image's vectors go with its rows.
- A query longer than CLIP's 77 tokens is never a confident image match. A
  screenshot of text had ranked first for 57 of 102 SWE-bench issues.
- A key-like secret whose random part happens to open on `FAKE` or `DUMMY` is
  no longer taken for a declared test dummy.
- Long log lines, attention rows and feed entries in the portal wrap instead of
  cutting off the reason.
- `measure_the_store_at_scale` takes each size's idle RSS as the median of five
  fresh opens, so a bimodal first figure on a hosted runner no longer fails the
  release suite (#199).

### Added

- The portal matches Semlith Cloud on what the two share: full text on hover
  for anything cut off and a tip on every progress bar; sortable columns marked;
  filters and tabs kept across a reload, and the setup wizard too; a busy
  wizard button that says what it is doing; search store chips, the budget tip
  and the store before each result path; the ledger's read bars on one scale
  (a session that sent more than the whole file overflowed), its savings tables
  and chain footer; a "chain verified" chip on reports; a store error card and
  nav badge, an empty Stores state and a Sources table in Inside the index; the
  Review tab's loading state and the wizard's "nothing in the grey zone" note.

### Changed

- `semlith index -v` splits the writer's time by part: rows and their keyword
  index, eviction, graph, vectors, commits, saves, hashes and the vector cache
  (#198). On a rented NVIDIA L4 the writer was about 30 % of a 93,563-chunk run,
  the same on the container's local disk as on its network volume, and nearly
  all of it SQLite: chunk rows, symbols and edges, and commits. The writer's
  per-row inserts now reuse prepared statements, which cut its time by 6–8 %
  there, and a chunk's keyword entry is written by its insert rather than a
  trigger, which cost twice the row's own insert (measured on 8,000 chunks of a
  real store). An older binary that puts the trigger back is undone at the
  next write.
- A failed known-answer check names every chunk under the floor, not only the
  worst (#197).
- `semlith setup` says what `--hook-mode gate` buys where the choice is made,
  and docs/clients.md records the measurement behind it (#189).

### Security

- rustls 0.23.45, past RUSTSEC-2026-0285 (TLS 1.3 handshake messages accepted
  across encryption levels).

## [0.37.0-rc.3] - 2026-10-05

### Added

- A store opened through the library can be given a vector cache of its own:
  `Semlith::vector_cache` takes a `cache::Location` (a file and a cap), and
  that store's index runs read and write that cache and never the machine's.
  A cap of 0 turns the cache off for that store only. `cache::stats_at` reports
  one cache's rows, size and hit rate, and `cache::clear` deletes one. The
  binary never sets one: its machine-wide cache, the
  `SEMLITH_VECTOR_CACHE_MB` cap and the portal's cache settings are unchanged.

### Changed

- `semlith cloud status` reports how many chunks the organisation indexed this
  month against its cap (`12,400 of 100,000 chunks indexed`) when the host
  counts chunks; `semlith cloud push` states the host's estimate
  (`about 1,400 chunks to index`) and its `--json` report carries
  `estimate_chunks`. Against a host that counts minutes both read the minutes
  it sends, as before.

## [0.37.0-rc.2] - 2026-10-04

### Fixed

- An image whose extension misnames its format - a PNG saved as `.jpg`, as
  image generators and chat apps often save them - is indexed by its bytes.
  It had failed as a malformed JPEG ("Illegal start bytes") and was never
  searchable.

## [0.37.0-rc.1] - 2026-10-04

### Semlith Cloud, from this machine

Nothing changes for anybody who never signs in: with no `~/.semlith/cloud.json`
the binary makes no outbound connection and starts no thread for the cloud.

- `semlith cloud login [<org>]` signs in by a code approved in the browser (the
  device authorization grant), or with `--token` checked against the host
  first. The token is kept owner-only in `~/.semlith/cloud.json`, one entry per
  host and org, and is sent to that host and no other. `logout` forgets it;
  `status [--json]` prints the org, its stores with each source's revision and
  lag, and the month's usage.
- `semlith cloud connect <org>` adds the org's stores as remote stores named
  `<org>/<store>`, listed by `stats`, `files`, `semlith_stats`, the Stores page
  and Search's picker with a `remote · <org>` badge, and refused by every write
  path with a sentence saying why. `disconnect` takes them off and leaves
  `registry.json` byte for byte as it was.
- A search naming a remote store, or none, is one list: remote hits merged with
  local ones by score under the same `k` and budget, each with its badge,
  revision and lag. Other tools naming a remote store are forwarded to the org's
  MCP endpoint. An unreachable or refusing host costs one line naming the stores
  skipped; the local answer is whole.
- `semlith cloud push <org>/<store> <dir> [--wait] [--prune]` sends only the
  files whose hashes changed, after semlith's own refusals. A push that would
  remove files the store's uploads hold and the folder lacks is refused with
  their names unless it says `--prune`; the portal asks first.
- `semlith cloud sync <store> on|off`: per store, off by default, the ledger's
  rows (when, client, session, tool, tokens; never the query text) go to the
  org's ledger once a minute, at most 1,000 at a time. A new `synced_at` column
  records what was sent.
- `semlith cloud report` and `semlith cloud replay`.
- Settings › Cloud draws both states; the Ledger page says what is syncing, the
  Privacy page what leaves the machine and when, the daemon card `· cloud:
  <org>`, and `semlith doctor` has a cloud line.

### Added

- `Semlith::index_paths_under`, `Semlith::index_rest_under` and
  `Semlith::undo_run`: a run under a control an embedder drives (pause, yield
  and continue from `IndexReport::pending`, stop and undo every slice's
  `written`), each taking the store's lock as `index_paths` does.

### Fixed

- An MCP client reached over HTTP is labelled by the `Semlith-Host` header its
  stdio proxy sends, never by the ancestry of the daemon serving it. A daemon
  started from a terminal filed every HTTP client under that terminal's app
  ("flow-test (Claude Code)"); an embedder calling `semlith::mcp::answer` gets
  no host unless it sets `Session::host`.
- A stopped run's undo no longer archives the run's own definitions as symbol
  history. Undoing a 400-file run left 600 rows in `symbols_past` for code the
  store never held; `forget` and re-indexing keep their history as before.
- `semlith search` answers from connected remote stores too, not only the MCP
  tool and the portal.
- `semlith cloud replay` says once, not twice, that session replay is off for
  the org.
- The model cache is created private (0700) when it does not exist yet. Left
  to the download it took the umask, and on Ubuntu, whose default is 002, the
  first run downloaded the model and every later run refused the
  group-writable directory.
- Markdown heading names drop their inline emphasis, code spans and links: a
  Confluence heading `## **Making purposeful content**` was named with its
  asterisks in search and the graph. Existing stores keep the old names until
  those files are re-indexed.
- A finished run's history row is written before anything can read the run
  as finished; a daemon stopped right after "done" could lose it.
- With the cloud unreachable, the search summary counts its stores as
  skipped, not as 0 hits; a remote store the cloud no longer offers says so in
  Settings › Cloud; `cloud status` sizes caps in GB.

## [0.36.0] - 2026-10-02

### Search on a store of many repositories

**Search has no graph list.** On the 727-question accuracy benchmark of
2026-10-01 over the 70-repository, 879k-chunk corpus, search scored the same
without the graph walk as with it (398 against 397 of 507 development
questions, 165 against 165 held out) while the walk took 112 of the 328 ms a
search spent in the store at the median. Search now fuses the vector, keyword
and image lists; `neighbors`, `impact`, `path`, `trace` and brief's callers and
callees still read the graph. No hit is labelled `graph` and the `provenance`
field is gone.

**Every lookup tool can be scoped.** `semlith_brief`, `semlith_symbol`,
`semlith_neighbors` and `semlith_impact` take `path`, `ext` and `lang` as
search does, on MCP, the CLI and the portal's routes. A scope narrows the
definitions in SQL and keeps every caller, callee and reached row outside it
out — `impact` checks it at every hop — so a name defined in another repository
of the same store no longer answers (#170).

**The right repository first, unscoped.** On the 70-repository corpus an
unscoped question answered 15 points worse than one scoped to its repository.
Search now lifts the repository the head of the answer agrees on (a repository
is the nearest directory holding `.git`, so a store of one project is
unchanged), lifts further a repository the question names, adds the
definitions of identifiers a sentence names as a list of their own, and ranks
release notes last unless the question is about releases. On the frozen 727
questions, answers within 4k tokens:

| | development (507) | held out (220) |
|---|---|---|
| unscoped search | 319 → 340 (26 wins, 5 losses) | 134 → 145 (13 wins, 2 losses) |
| scoped search | 397 → 408 (11 wins, 0 losses) | 165 → 170 (6 wins, 1 loss) |

**Faster on a large store.** Through the daemon on the 879k-chunk corpus, three
sessions each, against 0.34.0 on the same machine the same evening:

| | 0.34.0 | 0.36.0 |
|---|---|---|
| concept search, p50 / p95 | 402-475 / 731-1 298 ms | 53-83 / 128-160 ms |
| identifier search, p50 | 140-271 ms | 16-27 ms |
| scoped search, p50 | 547-591 ms | 57-68 ms |

A scoped search resolves its filter through the chunks' file index instead of
testing every chunk's path, filters the keyword list in memory instead of
joining every match to its file, and keeps the last resolved filter until the
store changes. Asked the same query unscoped and scoped, a scope's first call
is still about twice an unscoped one (62 against 32 ms) and a repeated scope
close to it (38 against 34 ms); the rest is #183.

**A faster keyword list.** English stopwords leave the keyword list's query;
on the 879k-chunk corpus that took it from 884 to 226 ms at the median with the
same score on the 507 development questions (408 and 340 against 407 and 340).

### What semlith costs an agent

**Eight tools listed, not sixteen.** Every tool definition is sent with every
request an agent makes. `tools/list` now carries the eight read tools agents
call — search, brief, read, files, symbol, neighbors, impact, stats — with the
arguments they need declared: 7 330 bytes to 2 633, and what semlith adds to an
Opus request from 3 073 tokens to 1 323, measured on its first turn. Clients
offer an agent only listed tools, so the other eight — the three writes,
reports, pattern, path, trace and languages — are the CLI's and the portal's;
`SEMLITH_MCP_TOOLS=all` in the server's environment lists them again.

On the agent benchmark's 50 held-out questions, an Opus session with semlith
installed now costs $0.071 against $0.076 with grep alone (it cost 19 % more on
2026-10-01), with the same hits, and a Haiku session $0.067 against $0.082 with
45 hits against 42, calling semlith in 48 of 50 sessions.

**Caller questions go to the graph tools.** The skill, the rule block and the
server instructions send "who calls" to `semlith_neighbors` and "what breaks"
to `semlith_impact`, which found 91 % of callers against search's 76 % and were
never chosen in 150 agent sessions, and send "where is" to search rather than
brief. The skill is shorter, and it and the research agent now say what grep
cannot do: PDF, Word, PowerPoint, Excel, OpenDocument, EPUB and HTML are indexed
as text, and answers about them come from semlith.

**The hook sends document reads to semlith.** A `Read`, `cat` or `head` of a
Word, PowerPoint, Excel, OpenDocument or EPUB file the store holds is refused in
every hook mode, with the call that returns its text: the tool would only show
the zip's bytes, and on 2026-10-01 agents without semlith made up half their
quotes from these files. A PDF read, and `pdftotext`, `textutil`, `unzip -p` or
`pandoc` on a document, are nudged instead. A session that has called semlith
is no longer nudged at all, and the Read nudge names `semlith_read` only.

**The portal says which tools agents are offered.** Agents › Tools lists the
eight first and marks the rest "CLI and portal", and the tool-list cost is
counted over the eight it is sent with.

### Fixes

- A folder added to a running store is watched from that moment; it used to be
  indexed once and then not watched until the daemon restarted (#180).
- The portal on Windows no longer reports ERR_CONNECTION_RESET (#181). The
  daemon closes after every response, and a socket closed with bytes unread
  in it is reset rather than closed; a browser that receives the reset
  discards the response it has already read. Every response now ends with a
  lingering close: the write side is shut, then whatever the client still
  sends is read until it closes or 500 ms pass. Separately, a socket a browser
  opens ahead of its requests no longer holds a worker: eight of them held the
  whole pool until the 30 s read timeout. `SEMLITH_HTTP_TRACE=1` writes one
  line per connection to the daemon's log, which is how the cause was found.
- A store deleted while the page was polling is no longer opened again in the
  moment between leaving the served set and leaving the registry, which
  recreated and re-indexed it.
- The Graph route reads under a 15 s limit and answers 503 naming how to scope
  it past that, so no request holds a worker for minutes on a very large store
  (#173).
- `Inside the index` keeps each store's measure until the store changes and
  measures a store over 20 000 chunks on a thread of its own, so a cold measure
  no longer competes with every other route (#175).
- The accel countdown test measures the gap between its clock and the lane's
  and allows for it, so a preempted runner cannot push it out of bounds
  either way (#177).

### Installing

**Releases are attested and the installers check them.** Every release
archive, `SHA256SUMS` and both installers carry a GitHub artifact attestation
signed by the release workflow. `install.sh` and `install.ps1` run
`gh attestation verify` on the archive when `gh` is installed and logged in,
refuse an archive that fails, and say so when the check could not run. The
installers are attached to each release, so a version can be read before it
runs; `install.sh` runs from one `main` call, so a truncated download executes
nothing; curl is held to https and TLS 1.2. The README has a Security section.


## [0.35.0] - 2026-10-02

### The portal, redrawn

**Nine pages in three groups, and a page per store.** Home, Stores, Search
and Graph; Agents, Ledger and Reports; Privacy and Settings. Each store has
its own page with Overview, Files, Review, Runs and Settings tabs. Phone,
tablet and desktop widths each get a layout of their own, and light, dark and
system themes follow the machine until one is picked.

**A first-run screen and a five-step wizard.** With no store yet the portal
opens on a Welcome screen that checks the machine for real — model on disk,
clients found, the endpoint answering. New store walks through Name,
Sources, Review, Index and Connect: folders by browsing, pasting or dropping,
repositories found beside them kept together or split one store each, every
sensitive file shown with its risk before anything is indexed, and the
clients found on the machine registered in one step at the end.

**What the older portal had, folded in.** Pattern is a fourth Search mode
beside Ranked, Brief and Exact. Prices sit in the Reports savings picker and
on Settings. Usage from client logs is a Ledger switch, and adds a model
column to Sessions. Re-pointing a moved root and trusting a repository are
on the store's Settings tab. Install update follows Check for updates.

**Live without rebuilding.** Over a running index the Runs tab, a store's
Settings and Settings › Performance are patched in place: the Pause button
you pressed stays where it was with the focus on it, and a half-typed store
name survives every poll.

**A large store's Graph page no longer holds the daemon.** On the 879k-chunk
benchmark corpus the Graph page's first fetch took minutes, and every other
route waited behind it. The drawing now reads the store on a read-only
connection of its own, so Search, Home and the rest keep answering (worst
0.83 s while a graph was drawn), and it is cheaper: the default view drew in
57 s and now takes 5-10 s the first time and under 0.1 s after.

**Add sources adds a folder.** Adding a folder to a store that already has
roots posts `add_roots`, so the folder becomes one of its roots before the
boundary check; an agent's index request keeps the boundary it always had.

**Loaders are the loading.** The boot animation and each page's loader stay
exactly as long as the fetches they cover, and go the frame they answer.

### Dropped folders resolve to their real path

**A drop on the portal finds the real path, and uploads nothing.** No browser
tells a page where a dropped file lives, so the page sends what it can see —
name, kind, size, modified time, and a folder's first-level names — to the new
`POST /api/drop/resolve`, and the daemon finds the path. On macOS it reads the
drag pasteboard Finder wrote, exact and in about 0.1 s, believed only when it
changed since the last drop and holds exactly the dropped items. On Windows it
reads the selection of open Explorer windows. Everywhere else, and after those,
it asks Spotlight, Windows Search, `plocate`/`locate`, localsearch or Baloo,
then walks the stores' roots and the home directory, keeping only candidates
whose fingerprint matches. One match is resolved, several are offered as a
pick, and a path under a temporary directory is refused with "extract first".
The call stays under 2.5 s. On this M1 a README with many copies on disk was
singled out by Spotlight and its fingerprint in 0.51 s.

**"Index with semlith" in the file manager, when asked.** `semlith setup
--file-managers` adds a Finder Quick Action, an Explorer verb and Send to entry
through a windowless launcher, or a Nautilus script, a Dolphin service menu and
a Thunar action merged beside the user's own. Each runs the installed binary's
`index` on the selection. `--no-file-managers` removes them. It is the CLI's
only: a drop on the page already does what it offers, so the portal has no
card for it.

**Safari drops take the real path.** Safari writes a dropped item's path into
a text field, so in Safari the drop zone carries an unseen one and a drop is
added from it exactly, with no lookup; the lookup runs only if nothing lands.
Chrome and Firefox write no path into a field and go straight to the lookup.
Every drop ends in the paste box when nothing finds it. On Windows a Windows
Search answer on any drive counts, not only under the profile.

### From a manual walk

**Read and decided the way people use it.** Every dropdown is the portal's
own, drawn like the Graph's store picker. Long paths lose their start, never
their end, with the whole path on hover, and text no longer runs out of its
card. A store's Review tab filters by risk, applies suggestions and scrolls in
its card; the wizard keeps its scroll on every decision, and its scan is shown
over four to eight seconds unless the real scan is slower. A run's bar follows
the whole run and never jumps back; its live log fills. Controls that wait on
the daemon spin and keep their focus. Dialogs close by their buttons or Escape
only. The folder picker selects on a click and opens a folder on a
double-click. Path from here opens on what the symbol calls. Check each lane
shows what it found, a lane's downloaded files can be removed, and lanes built
for another OS are set apart. The graph moves as it did before 0.35.0, with
the v6 lines. Phones and tablets get the clear breaks fixed: the search
toolbar, wrapping tabs, stacked review and history rows, a graph sized to the
canvas.

**Index health reads each store once.** The report's unresolved-names pass
groups by target before testing each, and both aggregates are kept per store
until its graph changes: 16 s the first time on the 879k-chunk corpus, about
1 s after.

**`semlith start` and `semlith upgrade` say it once and say it right.**
`start` against a running daemon prints one line and one link per daemon
rather than per store. `upgrade` no longer reports a failed restart over a
daemon that came up on the new binary: re-registering the login service had
already replaced it, and the restart that followed raced the old one exiting.

### The portal's v6 backend

**Stores are made, named and set from the page.** `POST /api/store/create`
makes an empty named store and serves it at once. `POST /api/store/settings`
renames a store (its directory moves with its name, and an agent's next
`store:` resolves without a restart) and sets what it holds (`kind`), the
preference a bare search or brief takes for it (`lean`, over MCP too), whether
it follows file changes (`watch`), whether its retrievals are recorded
(`record`) and whether its walks honour `.gitignore`. The keys are additive in
`registry.json`, and their defaults are what every store did before.

**Review decides several files at once.** A person may now decide about many refused files in one request
(`POST /api/refused/decide`: in, redact, out, reset); each file is still its
own decision and its own ledger row, a credential file is still never let in,
and no agent can reach the route. Keep out is a recorded decision that leaves
the waiting list until it is reset, and the wizard can decide files a held scan
offered before any pass ran. Every review row and scan item carries a risk read
off the scan's own verdict — risk, band, likely, tone, kind, why, the masked
evidence and a suggestion. `GET /api/decisions` lists the person's and the
rules' decisions.

**Index runs are kept.** Finished runs are written to the store's
`runs.jsonl` with their stage times and log, and `GET /api/index/runs` lists
them after a restart. `POST /api/index {store, files}` re-embeds exactly those
files whatever their hash, as one run.

**The ledger can be paused, and a broken chain repaired without a rewrite.**
`POST /api/ledger/recording` pauses and resumes recording, kept across
restarts; a resume chains to the last real row. `GET /api/ledger` names the
first row that does not verify, and `POST /api/ledger/verify {repair: true}`
appends a note row per break instead of editing anything. `--no-ledger` now
stops rows written through `/mcp` too.

**Session replay is on by default.** A settings file that switched it off
stays off.

**Airgap can be switched on at runtime, and every outbound connection is
counted.** `POST /api/airgap` refuses what `--airgap` refuses — `add`, model
and pack downloads, the upgrade check (which the portal's Check button reached
under `--airgap` until now) and `prices update` — and `/api/privacy` lists
every connection the daemon opened, by feature and host.

**Start at login, one client at a time, and what each tool costs.**
`POST /api/login-item` installs or removes the login service.
`POST /api/agents/register` registers or unregisters named clients, backing a
file up before it is cleaned. `GET /api/agents` says which clients are
registered and each tool's typical answer size, from this machine's ledger
once there are rows enough.

**Search and brief answers carry what the agent sees.** A locate search carries
the tool's own line per hit, its token cost and its cut; a brief carries the
tool's exact text.

## [0.34.0] - 2026-09-30

### What the documents hold, counted

**Inside the index counts pages, slides and cells.** The prose panel showed a
file count for every kind of document. It now shows what they hold: PDF pages,
the slides of `.pptx` and `.odp` decks, the non-empty cells of `.xlsx`, `.ods`,
`.csv` and `.tsv` sheets, and notebook cells, as `412 pages · 9 PDFs`. Each
reader counts in the same pass that extracts the text, and the count is kept in
a new nullable `files.units` column. A PDF's text is unchanged byte for byte:
the document is parsed once for both its text and its page count.

**Older stores are counted on their next index pass without re-embedding.** A
store written before 0.34.0 opens as it is. The page says how many files are
not counted yet, and the next run or start-up catch-up reads only those files
again, for their counts. No chunk, vector, symbol or search row changes.

**Inside the index no longer stalls other reads.** A cold measure of a very
large store read every chunk while holding the lock every read route shares.
On the 879k-chunk corpus this held the Stores list for about five minutes. Each
store is now measured on its own connection.

### Model, tokens and cost in the ledger

**Each ledger row can show the model, tokens and cost of the call that made
it.** MCP does not carry any of the three, but each client's own session log
does. With **Usage from client logs** on (Privacy page, or `semlith ledger
--usage on`), semlith matches each of its rows to the tool call in that
client's log by tool, time and arguments. It takes the model and the input,
output, cache-read and cache-write tokens of the request that issued the call.
The Ledger page gains a Usage tab with totals per client and model, and
`semlith ledger` prints a usage line under each row. The setting is off by
default. Off, no client log is opened. On, logs are opened read-only and only
the model id and the numbers are kept. A client that keeps no readable log says
`not recorded` rather than being estimated.

**Cost comes from a models.dev price table built into the binary.** Where the
client records its own cost, that figure is used. Otherwise cost is the tokens
at the model's price, with context tiers and cache rates, in a trimmed snapshot
of [models.dev](https://models.dev) (MIT): 1,110 models across the vendors and
the gateways the supported clients use. `semlith prices` shows the table in use
and one model's rates. `semlith prices update`, or **Update prices** on the
Ledger page, fetches a fresh table from models.dev. It runs only when asked and
is refused under `--airgap`. Every priced row names the table and date it was
priced with. The Agents page has a **Model prices** card showing the table's
source and date, with the update button.

**Savings figures are priced from the same table.** Before 0.34.0 the savings
report, the Reports page and the Ledger's sessions table offered three
hard-coded Anthropic prices. They now offer a model per vendor the supported
clients use (Claude, GPT, Gemini, Grok, DeepSeek, Kimi, GLM, Mistral), and
`--model` accepts any model in the table. The Ledger's Sessions table has no
picker any more. Each session's saving is priced at the model that session ran
on, from its client's log, and a session whose model is not known shows no
amount. The default is `claude-sonnet-5-5`. `Sonnet 5`, `Opus 5`
and `Haiku 4.5` still work, and are priced at the table's current rate for
those models instead of the old fixed numbers. Reports that name them will show
different amounts.

### Fixed

**Doctor reads IO CLI's user-scope registration.** `io mcp add --scope user`
writes `~/.io-cli/io.toml`, which doctor never read, so a registered IO CLI
showed as `installed, not registered`.

**A correct steering hook no longer reads as stale** when another tool keeps
its own hooks in the same Claude Code `settings.json`. The hook was checked by
writing the whole file back and comparing it as text. It is now compared entry
by entry.

**The Doctor page colours each Skill & hook part by its state.** `hook present
(soft)`, `always loaded` and `research agent` were amber even when healthy. A
stale skill or hook now puts `semlith setup` in the To-fix column, and the
header's count includes it.

## [0.33.1] - 2026-09-30

### Search answers on a large multi-repository store

Found searching the 70-repository benchmark corpus (879,439 chunks, 66,333
files) through the daemon: every search ran for 31 to 244 seconds and then
failed with "too many SQL variables", and other searches queued behind it.

**The graph list's walk is bounded.** The walk resolved every name it reached
in one SQL `IN` list, past SQLite's limit of 32,766 variables;
`symbols_by_names` now queries in batches. It visited up to 2,000 names in
alphabetical order, and now visits at most 128, heaviest first. It also walked
through and into names with hundreds of definitions — `get` has 712 — and
joined every candidate definition. A name with more than 32 definitions is no
longer walked through or into by search; `semlith_neighbors`, `semlith_impact`
and `semlith_path` still resolve every edge.

**Seeding the walk uses an index.** The walk's seeds were looked up by chunk
with no index on `symbols.chunk_id`, a scan of 1.25 million rows per seed
chunk. An existing store builds the new index on its next open. The change is
additive: nothing is re-indexed and the store format is unchanged.

**A failed graph list no longer fails the search.** It is logged, and the
vector and keyword lists answer.

Measured through the daemon at 879,439 chunks on the M1 (8 GB), over three
sessions: a concept search p50 257 to 363 ms and p95 500 to 920 ms, an
identifier search p50 about 100 ms, and no errors. Retrieval is unchanged: the
development set scores 56/61/67 of 77 at hit@1/3/8 with every question's rank
identical to 0.33.0, and the sealed set 25/27/28 of 30 on both 0.33.0 and
0.33.1. The full table is in `docs/performance.md`.

### Exact search finds every line ripgrep finds

Found comparing exact search against ripgrep over the same 66,333 files on the
benchmark corpus, where one pattern counted 67 lines against rg's 68.

**A `<` in HTML text no longer hides the lines after it.** The HTML reader read
every `<` as the start of a tag and skipped to the next `>`, so text such as
`input.pos < input.size` in the zstd manual dropped the thirteen lines up to the
next `>` from the index. A `<` now starts markup only when a letter, `/`, `!` or
`?` follows it, as a browser reads it. EPUB chapters use the same reader.
Already-indexed HTML and EPUB files pick this up when they are next re-read.

**Every file is searched, and every line keeps its number.** Exact search skipped
any file whose stored chunks did not start at line 1, so twelve Markdown files on
the corpus were never searched, and it could shift line numbers after a gap
between chunks. A line no chunk holds is now an empty line.

## [0.33.0] - 2026-09-30

### Twelve clients, each tested every release

**`semlith setup` supports twelve clients:** Claude Code, OpenAI Codex,
OpenCode, IO CLI, GitHub Copilot CLI, GitHub Copilot in VS Code, Gemini CLI,
Claude Desktop, ChatGPT desktop (the Codex app), Zed, Cline and Cursor
(Cursor's connection is tested, its tool calls are not). Sixteen clients are no longer supported, because one maintainer
cannot verify twenty-seven vendors each release and three of them had been
renamed or shut down unnoticed: Kiro, Qwen Code, Amp, Crush, Droid, Goose,
Amazon Q Developer CLI, OpenClaw, DeepSeek-TUI / Codewhale, Warp, Windsurf /
Devin Desktop, JetBrains Junie, Roo Code, Kilo Code, Continue and LM Studio.

**Upgrading cleans up after them, once.** The first `semlith setup` on 0.33.0
removes from those clients only what semlith wrote there — the `semlith` server
entry (when it launches or points at semlith), the rule block between semlith's
markers, and a skill link into semlith's own skill directory — keeps every other
byte of each file, backs each edited file up beside itself as
`<name>.semlith-backup`, and lists every removal. A second run removes nothing.
To keep using semlith in one of them, add it back by hand from that client's own
MCP documentation: the command is the absolute path of `semlith` with the one
argument `mcp`.

**Zed and Cline are registered by setup.** `semlith setup --register-all` writes
Zed's `~/.config/zed/settings.json` (`context_servers`) and Cline's
`~/.cline/data/settings/cline_mcp_settings.json` (honouring `CLINE_DIR`). A Zed
settings file with comments or trailing commas is left untouched and its stanza
printed with the reason.

**ChatGPT desktop (the Codex app) is registered by setup**, into the
`~/.codex/config.toml` it shares with the Codex CLI: by the CLI's own
registration where the CLI is installed, and by `--register-all` otherwise.

**Every client on macOS, Linux and Windows.** `docs/clients.md` gives each client's
file for each system — Zed's `%APPDATA%\Zed` on Windows, Claude Desktop's Linux
beta and its Microsoft Store copy, VS Code's profile `mcp.json` per system — and
a fence's `os=` takes a list. On Windows `semlith setup` finds a CLI through
`PATHEXT`, so the `.cmd` shims npm installs (Gemini CLI, Copilot CLI, Codex,
VS Code's `code`) register instead of reading as not installed. A client whose
CLI is missing but which is installed is written through its file, and Codex's
`config.toml` gains the semlith table the same way, which is how the ChatGPT
desktop app is registered without the Codex CLI.

**Every retrieval is filed under the app that made it.** Several clients name
themselves only by their MCP library — Claude Desktop, Zed, Copilot in VS Code
and Copilot CLI all say `mcp`, IO CLI says `rmcp` — and the Codex CLI and the
ChatGPT app share one name, so the ledger and the access report filed them
together. `semlith mcp` now reads which app started it and tells the daemon, and
each ledger row and each Connected row carries the documented client name and
the client's own version. The Agents page lists one row per app with its
session count, a closed client leaves the list at once, and an idle one stays.

**A daemon restart no longer breaks connected clients.** A client's `semlith
mcp` held the daemon's token from its first call, so any restart of the daemon —
including the one `semlith setup` now does on upgrade — failed every later call
until the app was restarted. A call now follows the daemon through a restart.

**Nothing is created for a client that is not installed.** A skill link, a rules
file or a configuration file is written only where that client's own directory
already exists.

### Faster with the Neural Engine off

Indexing on the CPU and the Core ML GPU, with the Neural Engine switched off,
measured 66.3 chunks/s p10 on the M1 Air against 37.7 for 0.32.0, the same day
through the same harness (#164). The GPU models accumulate in fp16, the Core ML
pack moves to version 2 with GPU buckets at 128/192/256/320/400 tokens, and the
Core ML worker copy is renewed (`accel/coreml-worker-v2`). The first start after
the upgrade downloads the new pack (148 MB) and compiles it once.

### Fixed

- **Copilot in VS Code refused every chat with semlith enabled** ("tool
  parameters array type must have items"). Every array parameter in the tool
  schemas now says it holds strings, and a test walks every tool's schema.
- **An upgrade left every client on the old daemon.** `semlith setup` and
  `semlith upgrade` now restart the login service when the running daemon serves
  another version (`launchctl kickstart -k`, `systemctl --user restart`, or the
  logon task ended and run again), and `semlith doctor` fails, naming the fix,
  while they differ.
- **`semlith doctor` reported the wrong start time for the daemon.** It read the
  discovery file's modification time, which every store open and key rotation
  moves; `daemon.json` now records when the daemon started.
- **Setup printed the agent key.** Printed stanzas name `${SEMLITH_AGENT_KEY}`;
  `semlith key show` is the one command that prints the key.
- **The access report filed every proxied session under one store with zero
  hits.** A reply is recorded against each store that answered it, with that
  store's hits.
- **The ledger chain could fork** when the daemon and a terminal search recorded
  at the same moment; reading the chain's tail and appending to it is now one
  transaction.
- **The stdio proxy's start line** names the daemon it forwards to, and no longer
  names an arbitrary store.
- **`semlith doctor` explains Gemini CLI's folder trust**, which disables
  user-level MCP servers in folders not in `~/.gemini/trustedFolders.json`.
- **Stopping the daemon mid-index printed an ONNX Runtime error** (#163). A
  shutdown now ends a run's slice at once and keeps what it embedded, and the
  daemon waits for every store's writer before it exits.
- A test of the Neural Engine compile countdown no longer fails on a slow runner
  (#166).

## [0.32.0] - 2026-09-29

### Indexing, several times faster on the machine you already have

**An index pass is three stages running at once.** A pool of threads sized from
the performance cores reads, hashes, extracts, scans, parses, chunks and
tokenises each file once; one writer commits rows and vectors and never runs a
model; an embed stage hands token-budget batches to every device with two in
flight on each and lands the vectors in id order. Before this release one thread
did all of it and ran the CPU's model inline, which was 64 % of a run while the
GPU lane waited for batches. Where the time went — walk, read and hash, extract
and scan, parse and chunk, tokenize, the wait on each lane, and write — is in
the run card, the daemon's log and `semlith index --verbose`, and the parts add
up to the run's wall time.

**The Neural Engine, on Apple silicon.** granite re-implemented in Apple's
Neural Engine layout and converted to Core ML at fixed shapes places 3 375 of
its 3 380 ops on the Neural Engine, and runs at 236.5 chunks/s on the M1 Air
against the CPU's 30.7, with every vector at cosine ≥ 0.9999 against the fp32
reference. `semlith setup` fetches the models (built in CI, pinned by digest);
the first start compiles them for the Mac, with its progress and the time left
on Machine limits: the lane takes batches 39 s after it starts on the M1, once
its longest bucket has compiled, and a later start, an upgrade included, is
ready in about 2 s. A run waits for a lane that is
on and still downloading, starting or compiling, and its card says what it is
waiting for; the CPU carries a run only when it is switched on or no lane is
ready or on its way. While the Neural Engine runs,
nothing else embeds beside it: two CPU threads cut it to a third, and the GPU
beside it adds 4 % sustained on a fanless Air (`semlith accel on gpu-beside-ane`
turns that back on). Without the Neural Engine the GPU runs through Core ML
(73.2 chunks/s on the M1, against WebGPU's 43.7). Every vector any lane returns
is checked finite and non-zero, and one that is not is embedded again on the CPU.

**A machine-wide vector cache.** The same chunk under the same model, variant,
chunking rules and truncation gets its vector from the cache instead of a
device: an edit re-embeds the functions it changed rather than its whole file,
and a second worktree re-embeds almost nothing. One file under the semlith home,
bounded by a least-recently-used cap (1 024 MB; Machine limits and
`vector_cache_mb` set it, 0 turns it off). `stats`, `semlith_stats`, the run card
and `index --verbose` show its size and hit rate. Compaction never touches it.

**A store that answers while it fills.** Rows are committed as they are written
and a pass starts on the files changed most recently — by modification time or
by the last commit that touched them, in every repository up to two folders
below the one indexed, code before licences within one commit — while the walk
of the rest goes on beside it. The writer runs up to sixteen windows ahead of
the devices, and the daemon no longer scans every file for a run's plan before
starting it. Keyword and graph questions answer about what has been read so
far; a semantic question embeds up to sixteen of its best keyword matches that
have no vector yet and says how much of the store is still pending.

**Everywhere else.** `semlith index` and `semlith watch` in a terminal use the
same lanes as the daemon. WebGPU prefers a discrete GPU over an integrated one
(`gpu_adapter` names one; `doctor --gpu` says which and why). A bulk index runs
at Utility QoS on macOS rather than background, below normal priority with
EcoQoS off on Windows, and under `Nice=5`, `CPUWeight=50` and `IOWeight=50` from
the systemd unit on Linux. The CPU lane runs granite on ONNX Runtime directly
with thread spinning off.

**Experimental lanes, built without their hardware.** NVIDIA's TensorRT for RTX
and Intel's OpenVINO, loaded from the vendors' own plugin execution providers,
and llama.cpp's server (Metal on macOS, Vulkan on Windows and Linux) on loopback
with a key only its worker holds. Each is off until turned on, labelled
experimental in `accel status`, `doctor --gpu` and the portal, says why it
cannot run on a machine without its device, and falls back. No throughput is
claimed for any of them. The CUDA lane becomes experimental too; a saved
`cuda: true` stays on.

### Fixed

- A store built with one of fastembed's own models no longer has its batches
  sent to a GPU lane, which runs granite and would have given it vectors from
  the wrong model.
- `semlith doctor --gpu` printed `n/a` for a lane that failed its check; it
  prints `FAIL`.
- A pack that fails its digest is deleted whole, not left half-unpacked.
- The GPU lane through Core ML was sent batches of one to three chunks on a
  model that computes eight at a time, so three quarters of its work was
  padding, and the lane's pace, read from those batches and charged for the
  wait of a second batch queued behind the first, cut the next batch further.
  A lane's batch is now a whole number of the model's calls, and its pace is
  its own time on the device. With the Neural Engine off, the M1 indexes at
  62.7 chunks/s p10 where it indexed at 16.0; the release's gate for that
  case, 80, is not met (#164).
- The vector cache takes 1.7 KB on disk a vector, where it took 4.7 KB: its
  table kept about a kilobyte of each row on the row's page and moved the
  rest of the vector to an overflow page of its own, so a full cache was
  three times its cap. A lookup takes 8.6 µs, where it took 27. A cache
  written by an earlier 0.32.0 build keeps its layout; deleting
  `cache/vectors.db` rebuilds it.
- `semlith stats` names every lane that is on, the Neural Engine and the
  experimental lanes included; it named only the CPU, the GPU and CUDA.
- `semlith accel status` shows the running daemon's lanes, so a Neural Engine
  compiling in the daemon no longer reads as idle in the terminal.
- A run's rate counts vectors that have landed, not rows written ahead of them.
- The portal's pages no longer wait seconds on a large store: the Stores
  figures read how many lines each file spans from a new index on the chunks
  table instead of every chunk's text (14 s to 0.2 s on a 600 MB store). It is
  built once when a store is first opened by 0.32.0.
- A daemon stopped while an accelerator lane was restarting no longer waits
  for the lane: batches queued on a lane that is not ready go to the CPU.
- A killed lane worker no longer takes the daemon down with it.
- The Neural Engine no longer compiles for minutes on every start or fails
  its start. Three causes. A worker with no batch for a minute was retired
  even while it was still compiling, so the compile was abandoned half
  written, the system's compiler went on with it anyway, and the next start
  compiled it again: a backlog of those once left a lane compiling for over
  two hours. macOS caches a compile under the program's name, so every new
  binary compiled all six buckets again. And each start waited for all six.
  A Core ML worker is now kept until its last bucket has loaded, runs from a
  copy of semlith kept beside the models, is ready after its longest bucket,
  compiles the rest at the priority of a user's request, lets one compile run
  at a time, and deletes the 94 MB a killed compile leaves behind. On the M1:
  ready 39 s after a cold start with all six compiled 2.5 min later, and
  ready in 2.1 s on every start after that, an upgrade included, where it had
  taken 15 min.

## [0.31.0] - 2026-09-28

### A store takes the disk its live content needs

A store kept current incrementally — by the daemon or `semlith watch` — only
grew. `exact.f32` was append-only and nothing rewrote it, SQLite kept its freed
pages, and retired definitions had no bound. On this machine the store for this
repository held 12,726 chunks in 281.7 MB, and a store whose files had all gone
still took 285.6 MB.

**`semlith compact`** gives the dead bytes back without re-embedding anything.
The full-precision sidecar is rewritten to the records whose chunk still exists,
byte for byte; where it covers every live vector the shards are rebuilt packed
full from it, which re-encodes the same values to the same codes; symbol history
retired longer ago than the retention (90 days by default, `--retention DAYS`,
0 keeps everything) is dropped; and the database's keyword index is optimised,
the file vacuumed and its log truncated. Searches answer with the same ids in the
same order with the same scores, rescored or not. `--dry-run` says what would be
given back and changes nothing; `--all` compacts every registered store; with a
daemon holding the store it goes through the daemon. On copies of this machine's
stores: this repository's 281.7 MB became 69.1 MB, the emptied benchmark store's
285.6 MB became 64.9 MB (what is left is 218,615 retired definitions still inside
the retention), and no store took more than 1.2 s. A store written before 0.23.0
has no full-precision copy to rebuild its shards from, so it is compacted as far
as it can be and told to re-index for the rest.

**The daemon compacts on its own.** A store that is idle — no run, nothing
queued, not paused — and more than 25 % reclaimable (and at least 1 MiB) is
compacted as a run with its own card, checked a minute after start and every ten
minutes after. Machine limits sets the threshold (0 turns it off) and the
history retention. A compaction can be stopped before it swaps anything in.

**What a store takes is shown.** `semlith stats` prints a `disk` line — total,
live, reclaimable and the reclaimable share — `semlith_stats` carries the same
figures, and the Stores page has a Disk column, a Compact action that asks with
the bytes it will give back, and an On disk tile that now sums the stores
themselves rather than the source they indexed. The crate exposes
`Semlith::compact` and `Semlith::footprint` so an embedder can do the same for
the stores it hosts.

**A reader sees a writer's new shards.** A long-lived reader — an MCP server, the
portal — re-read the shard directory only when it opened a store, so a shard a
writer created afterwards was never searched until a restart. It now re-reads it
whenever the store's generation moves, and a search that overlapped a
compaction's swap is asked again against the set on disk.

### Fixed

- A file refused for a secret it gained left its old text readable in freed
  database pages, the keyword index and the write-ahead log until a vacuum.
  Store connections set `secure_delete` (a whole-store delete measured 9 %
  slower), and a run that evicts a file for its contents scrubs the rest (#148).
- A key pasted as a search query was recorded in full in the ledger. The query
  goes through the same key scan the indexer uses and a live match is masked
  before the row is hashed, so the chain still verifies (#147).
- A model download that stopped receiving bytes left `semlith setup` waiting
  for ever with no message. Pinned models and CLIP are fetched under a watchdog:
  no bytes for 60 s (`SEMLITH_DOWNLOAD_STALL`) fails with the URL, the bytes
  received and the command to run again. Progress lines carry byte counts (#155).
- A file that a `.semlithignore` or `.gitignore` line excluded after it was
  indexed stayed in the store, searchable, for ever: only a file gone from disk
  was swept. The pass that records what a rule left out now evicts it. This
  repository's own store still held the 134 files 0.30.0's `.semlithignore`
  excluded.
- Machine limits notes ran a reason into the next sentence ("would allow 7 Room
  up to 8"), and the Stores page's Saved column broke inside a word.
- Three checks that failed intermittently now compare like with like: the
  native smoke's pause window follows the run's measured batch rate (#152), the
  drive's `threads each` check skips on a home whose value is saved (#153), and
  the extra-store memory check measures one server answering from one store and
  then from three, rather than two processes whose footprints settle up to
  120 MB apart for the same store (#149).

## [0.30.1] - 2026-09-27

### A long run stops re-checking what it has left, and its estimate moves

Found indexing the 70-repository benchmark corpus (about 67,000 files) from the
portal: every slice after the first spent a large share of its time re-checking
paths it had already admitted, and the remaining-time estimate froze at its
first figure.

**Slices check the files they reach.** Every slice after the first was handed
all the paths its run had not reached yet and held every one of them to the
boundary and the deny-list before embedding anything — two canonicalisations
and a `stat` per path, about 66,000 of them every 45 seconds. A continuation
slice now holds each file to the same rules as it reaches it, just before
opening it, so a slice costs the files it handles rather than the files left.
The rules are unchanged and every file is still checked before it is read; the
first slice keeps its up-front pass for the plan, the refused rows and the
evictions. The roots are resolved once per pass rather than once per file, the
slice's 45 seconds start after its setup, and the run's byte total is carried
from the first slice rather than re-measured with a `stat` per remaining file.
On the corpus the re-check took 12.6 % of the index writer's time in a quiet
run and 32.4 % in a loaded one; it now takes 0.1 %. The rate over slices 2 to
15, median of three runs each, went from 25.6 to 28.3 chunks per second
(1.11x): the rest of the writer's time is embedding, which this release does
not change.

**The estimate follows the run.** A window in which fewer than 1 % of the run's
bytes moved counted as stalled and kept the previous estimate, so any run
longer than about 17 minutes kept its first estimate to the end. Only a run
writing its index, or one that moved nothing in the window, holds it now; the
cap that stops the estimate more than doubling between two polls (#143) stays.

### Fixed

- The document reader no longer panics on text with a multi-byte character
  twelve bytes after an `&` ("end byte index 12 is not a char boundary"), which
  it did five times on the rust-lang/book documents.
- Machine limits states one figure for the vectors per store. A saved figure
  was clamped to the memory free that second, less the reserve, and read
  "311 MiB" on one poll and "0 MiB" on the next; it is never clamped below what
  the machine derives, and the poll reports the budget actually in force.
- A slice cut short counted the files it had refused as not yet reached, so a
  run with refused files settled on a total its counter never reached.

## [0.30.0] - 2026-09-26

### Agents use semlith, and it answers them well

A benchmark of 216 headless Claude Code sessions on 2026-09-25 found that the
setup `semlith setup` wrote got 7 % of an agent's lookups, and that forcing the
agent onto semlith cost answer quality, because the tools failed on exactly the
questions agents ask. This release fixes the tools first, then the levers that
bring the agent to them.

**What breaks if this changes.** `semlith_impact` walks from a definition, not a
name: `Fleet::search_preferring`, `module::function` and `Type.method` resolve to
the definition that owner holds, each reaching row carries the call-site line,
and the answer stays under 16 000 characters at any depth — past the cap, rows
collapse into per-file counts with a `more:` line. The same question at the
default depth was 75 012 characters on 0.29.0, over Claude Code's MCP limit.
The Rust extractor now records a method's owner and a receiver's declared type
(`self` in `impl T`, `x: T`, `T::new()`, a field `store: T`), so the two
`search_preferring` methods are told apart; callers of a name with several
definitions say which one they mean (`→ Fleet::search_preferring`).
`semlith_neighbors` and `semlith_symbol` take the same cap.

**Answers an agent can act on.** Paths in answers are relative to the store
root, named once at the top, and `semlith_read` resolves them — `src/lib.rs`
no longer matches the fixture copy. A locate row is one line and names the
definition a chunk is about with its start line (`search_preferring method
@3295`). `semlith_read` with a symbol name returns each definition whole, and
serves an edited file's current lines from disk, marked, through the same
secret scan. `semlith_symbol` takes up to 20 names and answers with one row per
definition. `semlith_files {tree: true}` gives a directory view with counts,
languages, per-file lines, symbols and first definitions, and what is on disk
but not indexed, and why. `brief` gives its one text span to code for a code
question, labels the others honestly, and leaves Markdown headings out of its
graph lines. Tests rank below product code unless the question names tests,
identical copies collapse into one hit, and `semlith_stats` collapses its long
tail. `semlith_search {exact: true}` is grep over the index: every indexed line
matching a regular expression, each file once, each line naming the definition it
sits in, within the same `max_tokens` budget as a locate answer, the rest as per-file
counts with the `offset` that continues — also `semlith search --exact` and the
Search page's exact view. `semlith_read` of a bare path reads the file, or past
8 000 characters lists its definitions; it used to answer "nothing indexed". A `git checkout` no longer marks unchanged files stale. A `.semlithignore`
leaves paths out of a store; this repository's leaves the retrieval corpus copy
out.

**Bringing the agent to them.** `semlith setup` sets `alwaysLoad` on Claude
Code's entry, writes a hook that reads `Bash` as well as `Read`, `Grep` and
`Glob` and names one concrete semlith call (soft by default; `--hook-mode gate`
or `hard` opt-in), a rewritten skill, and a read-only `semlith-explorer`
research agent. The server instructions name the indexed folders and route by
question. `semlith doctor` reports all of it, and `doctor --fix` clears a
per-project disable for the current directory.

### The secret scan tells test dummies from keys, and says what it did not index

A match that a declared rule says is a test dummy — a published documentation
example, a body saying `EXAMPLE` or `FAKE` or one character repeated, a
private-key header with no key — no longer refuses its file; one live-looking
match anywhere still does. A secret-sounding name assigned a random literal,
quoted or not, now refuses its file too, which catches an AWS secret access key
beside its id. Every file that was not indexed is listed, per store, in five
classes, and a secret carries a 0–100 % estimate that it is real with the
signals behind it. A person — never an agent, never in bulk — can accept one
file at a time, redacted or as-is, from `semlith refused accept` or the portal's
Index page after a scan; the acceptance remembers salted fingerprints, never
values, and a new secret refuses the file again. A credential file is never
acceptable. Every run opens with a model-free scan phase. `semlith index` on a
terminal stops for review only when something is the person's to decide; the
portal holds every scan for a look at its plan.

### The portal shows the plan before it embeds

The Index page's one button reads **Scan**: every run stops after its scan
phase and the page shows what it found — files to embed and their size,
unchanged, needing a decision, not indexed, and an estimate — even when nothing
needs a decision. Each held-back file is a row with **Accept redacted**,
**Accept as-is** (or **Accept**) and **Keep refused**, each accept behind a
confirm with an "I have reviewed this file" tick, and one line counts the files
not indexed that need nothing, with **Show files** to list them. The button then
reads **Start indexing**; an undecided file stays refused, and **Discard scan**
drops the held runs along with a store the scan made for a new folder. The Files page
gains a **Decisions** tab, which lists only what a person decided — accepted,
refused, or let through as test dummies — each with **Revoke** or **Refuse
instead**, and a **Tree** tab, an editor-style explorer that opens one folder
level at a time, with file icons, lines and symbols, and what is on disk but not
indexed greyed with why; the Indexed tab shows paths relative to the store root.
`POST /api/index` takes `review: "always"`, a
discarded scan's `stop` takes `delete: true`, and `/api/files?tree=1&format=json`
answers one tree level.

### Fixed

- The remaining-time estimate no longer jumps to minutes while a run writes its
  index, and never more than doubles between polls. Closes #143.
- `a_port_something_already_holds_is_seen_as_held` no longer races the rest of
  the suite. Closes #141.
- The daemon's watcher said `0 indexed at startup` for a catch-up it had only
  queued; it now says the catch-up was deferred, then what it found.
- `semlith start` no longer fails while a terminal `semlith index` is writing
  one of its stores. That store is named as waiting and opened, watcher and
  catch-up included, when the run lets go.
- Across several stores, `brief` names the store on every span and symbol, and
  a symbol's edges come from its own store rather than every store defining
  the name. A root-relative `semlith_read` that two stores both hold is refused
  naming each, as two roots inside one store already were.
- The server instructions stayed over their 600-byte limit by the length of
  "folders" when the roots did not all fit.
- The research agent reads a located span through `semlith_read`; `Read` is
  kept for files semlith does not index.
- A run card's plan line is updated in place, so a poll no longer rebuilds it.
- A run started from the portal shows its time estimate from the first batch:
  daemon runs now record the store's embed rate, and a store with none uses
  the last run the daemon watched.
- A `semlith_index` forwarded to the daemon names every refusal of the run,
  its skips by reason, and how many files await review, as the in-process
  reply does. Files left out by `.semlithignore` count in the skip total.

## [0.29.0] - 2026-09-25

### Eleven portal fixes found using 0.28.0

Using 0.28.0 day to day turned up eleven places where the portal said the wrong
thing, hid a control or made a common task slow. This release fixes those and
nothing else. Nothing in ranking, chunking or embedding changed. Stores and
settings are unchanged, so upgrading and downgrading need nothing.

**Index run cards count down.** A clock counting up from the button press told
someone watching a run how long they had waited, not when it would be done. The
index pass now measures each file it will open, one `stat` per file, and reports
bytes done against bytes total; a file being embedded counts in proportion to
its chunks. The daemon keeps a bytes/s rate over the last 10 s of active time,
and `/api/index/runs` carries `eta_ms`, `bytes`, `bytes_total`, `started_at` and
`finished_at` beside `submitted`. `eta_ms` is null until 5 s of embedding has
been seen and whenever the run is not running. A running card reads `about 3
min left`, `about 40 s left` or `almost done`, and `estimating…` until the rate
settles. A queued card reads `waiting 12s`. A finished card reads `took 5m 18s ·
finished 21:35`, timed from the run's start rather than its submission, without time paused, and
names any time spent queued separately (`· queued 1m 02s`). The "N runs queued."
note moved into the button row beside Start indexing and empties to nothing, so
a finished run no longer leaves a blank line above the cards.

**Stores can be deleted together.** The Stores table has a checkbox column, a
select-all per page, and a bar with **Delete N stores** whose confirmation names
each store. `POST /api/store/delete` takes `{"stores": ["a", "b"]}` as well as
`{"store": "a"}`. Each store goes through the same removal, and a store that
could not be deleted is named with its reason while the others still go. The
list form answers `{deleted, failed: [{store, error}], message}`: 200 if any
store went, and 409 with an `error` naming why when none did. The result note
shows above the table rather than at the foot of the page. The table's "See
what is actually inside the index" link opens Inside the index again; it had
pointed at Index since 0.27.0 split the page.

**Impact says what it shows and where to start.** The page keeps its layout. A
three-line guide under the figures says what reached, inferred and hops mean. An
empty page says how to get there from Graph and has an **Open Graph** button.
Arriving from Graph's **Blast radius**, the page answers in the store the symbol
was picked in, shown as an `in <store> ×` chip that clears the scope, and the
path finder and trace use the same scope. The Where column truncates, so Via
and Hops stay in view.

**Graph's rail keeps its buttons in view.** "Chunks it lives in" and "Blast
radius" were sticky at an offset that left them 18 px below the visible edge
once the side column became the scroller. They now sit in a footer of the side
column that does not scroll. A long symbol name ends in an ellipsis, with the
full name on hover, rather than breaking mid-word. The rail's lists were
centred at the width of their longest row, so a long caller spilled off both
sides of the panel and it scrolled sideways; they now fill the rail and every
row truncates.

**Smaller fixes.** Every paginated table opens at 5 rows per page; tables used
10, 12, 15 or 25, and the ledger's 12 and 15 matched no page-size button. The
Stores table keeps its page, page size and sort when a watcher write redraws the
page; each redraw used to put the reader back on page 1. On
Search, the hit count and timing moved out of the query box to the line under
it. In the Brief view, each span with text is drawn as the results view draws a
hit: a span card with a path header, line-numbered code and the lists that
found it. Spans the budget left without text are compact rows, and the token
footer is a strip of facts: tokens of budget, spans, counted with, and dropped.
On Agents, both rows of cards share one two-column grid and collapse to one
column at the same width, 899 px. On the Machine limits card, a lane's Remove
downloaded files button sits under the lane's name, closer to its lane than to
the next.

## [0.28.0] - 2026-09-24

### The service indexes 4.6× faster, the GPU works beside the CPU, and the run controls act at once

On the reference M1 (4 performance and 4 efficiency cores, 8 GB), the login
service indexed at 3.3 chunks/s while the same binary in a terminal did 28,
measured on 2026-09-23. Every throughput figure in the documentation had been
taken in a terminal, so nothing measured the path most users are on. Two of the
three machine limits the Index page offered were saved and never applied.
Watcher catch-ups ignored the concurrency limit, and Pause and Stop could take a
minute to act.

**Priority now follows the work.** The launchd plist asked for `ProcessType
Background`, which on Apple silicon keeps a process on the efficiency cores. A
process launchd starts that way cannot lift itself out: `setpriority` returns 0
and the scheduler priority stays at 4. The plist now asks for `Standard`, and the
daemon switches its own priority. One process-wide count covers every embed
pass: a portal run, a watcher catch-up, a watcher batch, `add`, and the query
embedding behind a search. When the count goes from 0 to 1, the daemon clears
its darwin background state. When it returns to 0, the daemon waits 300 ms and
sets the state again, so a burst of searches does not toggle it. Each switch is
logged with its direction and how long it took, which was under 100 µs in both
directions on the M1. `/api/about` reports the current state and the number of
switches. Every HTTP request lifts the daemon too, so Pause, Stop and a limit
save answer at once on a machine that is busy with something else. Only a
request that goes on to embed is logged; a portal page polling once a second
would otherwise write two lines a second to the log.
Measured on the M1 over the pinned corpus (the `src/` of v0.27.0, 3 746
chunks), three interleaved rounds, median: a portal run through the service on
the CPU alone ran at 15.1 chunks/s, 4.6× the 3.3 of 0.27.0's service, against
24.7 for `semlith index` in a terminal in the same rounds. That is 61 %, short
of the 85 % this release aimed at. The same binary started with `semlith start`
from a terminal reached 89 %, so the rest is how launchd schedules an agent's
threads on Apple silicon: they sit at priority 20 against 31 from a terminal,
and neither a QoS request nor `ProcessType Interactive` changed the rate. The
release record keeps it as an open question.

This trades some battery for speed. While it embeds, the daemon runs at full
priority on the performance cores, where before it ran on the efficiency cores
whatever it was doing. While idle it is in background state, as the old plist
intended. An idle daemon uses no CPU, so being idle costs nothing either way.

`semlith setup` and `semlith upgrade` rewrite an installed plist that still
says `Background`. `upgrade` also re-registers the login service, so the new
binary is what runs. Until the plist has been rewritten, `semlith doctor`
reports `FAIL service priority` and names the file. On Windows the logon task
is registered at `-Priority 5`. It used to run at Task Scheduler's default of 7,
below normal, and on Windows 11 that can bring EcoQoS throttling onto the
efficiency cores. While idle, the daemon sets itself to `BELOW_NORMAL` with
power throttling on. While embedding, it runs at `NORMAL` with power
throttling off. `setup`, `upgrade` and `doctor` treat a task at any priority
other than 5 the way they treat the old plist. The Linux systemd unit does not
change. An unprivileged process cannot lower its nice value again once it has
raised it, so Linux has no idle switch.

**Machine limits apply as soon as they are saved.** A new *threads each* value
reaches every writer at its next batch. A writer whose session was built with a
different thread count rebuilds the session there. Each run card shows the
thread count its session was actually built with. A new *MiB per store* value
applies to every open index at once, and any resident shards above the new
budget are released. Raising *runs at once* admits waiting runs at once, as it
did before. Lowering it now holds the newest runs above the limit at their next
batch and puts them at the front of the queue as `held`. They keep their list
of written files, so a later Stop still undoes everything they embedded, and
they resume in submission order as slots free. The environment variables keep
their precedence. The route's reply states the values the engine now runs with.
The limits line `semlith start` prints shows the values in force, so it no
longer says "1 embedder thread(s) each" while every session runs 4. A derived
*threads each* is split between the runs embedding at that moment rather than
the most that could be: a run going alone gets every thread, as it would in a
terminal, and each run rebuilds its session at its next batch when another
starts or ends. A saved or environment value is used as given.

**Values saved under 0.27.0 take effect now.** In 0.27.0, *threads each* and
*MiB per store* were written to `~/.semlith/settings.json` and then ignored.
After the upgrade they are applied. A *threads each* of 1 saved earlier now
limits every writer to one thread, on a machine whose writers were running 4.
If indexing is slower after the upgrade, check the Machine limits card, or
remove the field from `settings.json` to go back to the derived value.

**Everything the daemon embeds goes through one queue.** A watcher catch-up, the
walk of a whole root when a store is opened, is now admitted like a portal run.
It has a card of its own on the Index page, with kind `catch-up`, Pause and
Stop. A watcher event batch of up to 32 files still runs straight away, because
a saved file has to reach search within seconds. A larger batch, such as a `git
checkout` that touches thousands of files, is admitted as a run of kind `batch`.
With *runs at once* at N, no more than N runs embed at the same time, apart
from the event batches of 32 files or fewer.

**Pause and Stop act at the next batch.** The run checks its control before
every embedding batch, inside a file as well as between files. Before, it
checked once per file, and a file can hold thousands of chunks. Pause holds the
unflushed batch in memory and commits nothing partial. Stop inside a file
removes that file's rows along with every file the run wrote. The file's hash
is written only after its last chunk is durable, so a half-written file is
never recorded as indexed. The undo now removes everything and then writes the
index once. Before, it called `forget_held` once per file, and each call
rewrote the whole index. `POST /api/index/control` replies at once with the
requested state, `pausing` or `stopping`. The card shows that state as soon as
the button is pressed and changes to `paused` or `stopped` when the engine
confirms it.

**Stop can delete the store.** The Stop confirmation has a checkbox, "Also
delete the store". It is ticked by default when the store held no files before
the run, and unticked when it held content. The daemon records the pre-run file
and chunk counts on the run (`files_before`, `chunks_before`), so the page does
not have to guess them. With the box ticked, the undo is followed by the same
removal `semlith drop` performs: the store directory, its registry entry and its
watcher thread. The card then says the store was deleted. On Windows, an open
handle stops a directory from being removed, so the store directory is first
renamed out of the way. If the rename is refused, nothing is deleted and the
error names the directory. A partial delete does not happen.

**The chunks/s figure is a rolling rate.** A run reports `rate`, the chunks it
embedded over the last 10 seconds of active time, and `rate_average`, the rate
since its first batch. Paused and held time is excluded from both, as is the
time spent queued or walking unchanged files. `rate` is null only before the
first batch, and it is still reported while the index is being written to disk.
Watcher batch lines report how long the batch actually took. Every catch-up
used to print "in 0.0s".

**Idle sessions are released, and all readers share one query session.** ONNX
Runtime's arenas grow to the largest batch a session has run and never shrink,
so a writer that indexed once kept that peak for as long as the daemon ran. On
the M1 that came to 5 392 MB across seven stores on an 8 GB machine, measured
with `footprint` on 2026-09-23. A writer now drops its session, its arena and
its threads after 60 seconds without embedding, and loads them again on the
next embed, which takes about a second. The portal's reader and the MCP reader
used to hold one query session each. They now share one per model, and it stays
loaded, so a search never waits for a model load. `/api/about` reports
`sessions.writers` and `sessions.query`.
Measured with `footprint` on the M1, seven stores open, with GPU on: 452 MB
idle, 888 MB during a portal run of the pinned corpus, and 465 MB 60 seconds
after it ended, with no writer session loaded. 0.27.0 held 5 392 MB.

**Chunks are batched by length.** A batch pads every text to the length of its
longest one. The index pass used to embed chunks in file order, eight at a
time, so one long chunk made seven short ones as expensive as itself. It now
holds a window of up to 64 chunks, sorts it by length, and embeds it in batches
of 8 on the CPU, 16 on WebGPU and 64 on CUDA. The window is formed in walk order and sorted stably, so the same
corpus on one lane always produces the same batches. Sorting changes each
chunk's padding, so int8 vectors can differ in their last bits from the ones
0.27.0 made. On the M1, the pinned corpus (the `src/` of v0.27.0, 3 746 chunks)
on the CPU alone ran at 27.6 chunks/s sorted against 23.5 unsorted in the same
binary, median of three: 1.17×. A standalone script had measured 19.5 against
29.1 before the work began, but the unsorted path already embeds eight
neighbouring chunks of one file at a time, and those are close in length, so
there was less padding to remove than the script suggested. The release record
lowers the criterion from 1.3× to 1.1× and says why.

**The GPU works beside the CPU, on by default.** Each accelerator is a *lane*.
The CPU lane is the run's own in-process session. A GPU lane is a worker process,
`semlith __embed-worker <lane>`, which exchanges length-framed batches with the
daemon over stdin and stdout, and one worker per lane serves every run. Every
enabled lane takes the next sorted batch when it is free, so a faster device
ends up doing more of the work with no tuning. A driver crash kills the worker
and not the daemon. The worker's batch goes back to the queue for another lane,
the lane is marked `failed` with the reason, and the run finishes with the same
files and chunks. A batch that takes longer than 30 seconds fails the lane.
A worker that has had nothing to do for 60 seconds exits, and its GPU memory is
freed when it does.

- **WebGPU** runs on Metal on macOS, D3D12 on Windows and Vulkan on Linux,
  through Microsoft's WebGPU plugin execution provider 0.4.0. The plugin comes
  from its PyPI wheel, which is 5.2 to 13.1 MB depending on the platform. It
  runs the fp16 export of the same granite model at the same pinned revision,
  97.6 MB, because the int8 graph does not load on WebGPU. Only a hardware
  adapter is used. The following software adapters are rejected by vendor and
  name before anything is downloaded or any session is created: Mesa lavapipe
  and llvmpipe, SwiftShader, Microsoft WARP and the Basic Render Driver.
  lavapipe aborts the process on any MatMul. On the M1's Metal, at batch 16
  with length-sorted batches, the lane embedded 50.6 chunks/s. The CPU path of
  the time did 19.5.
- **CUDA** is available on x86_64 Linux in this release. It stays off until it
  is turned on explicitly, because turning it on downloads a 1.89 GB pack. The
  pack is Microsoft's ONNX Runtime 1.24.4 GPU build and NVIDIA's CUDA 12.8,
  cuBLAS, cuFFT, cuRAND, NVRTC, nvJitLink and cuDNN 9 libraries, all pinned by
  digest. A library the system already has at a compatible version is used
  from the system instead. The card is read through NVML, which is loaded at
  run time. A driver older than 525.60.13 is reported as too old and the card
  is not used. On Windows, an NVIDIA card is used through WebGPU on D3D12.
- **Switches.** `semlith accel [status | on <lane> | off <lane> | remove
  <lane>]`, the new Accelerators section on the Machine limits card, the
  `accelerators` key in `settings.json` and `SEMLITH_ACCEL` (for example
  `cpu,gpu`) all control the same lanes. `SEMLITH_ACCEL` takes precedence, like
  the other limit variables. By default CPU and GPU are on and CUDA is off. A
  change reaches every run at its next window of chunks. The CPU can be turned
  off only while a GPU lane is on and usable. With no usable GPU the CPU keeps
  indexing, and the card says it is the fallback. Turning a lane off never
  deletes what it downloaded. `accel remove` deletes it and reports how much
  space that freed.
- **Where each vector came from.** A store keeps a count of the chunks each
  variant embedded (`int8-cpu`, `fp16-webgpu`, `fp16-cuda`) in one meta row.
  `semlith stats` prints it as a `variants` line, and `semlith_stats` lists it
  along with the lanes that are on. Tested on the 2026-09-23 corpus, int8 and
  fp16 vectors of the same text agree at cosine 0.987.
- **Lanes are checked before they are trusted.** Before a lane's first real
  batch, its worker embeds 32 fixed chunks and compares them with CPU fp32
  vectors committed under `tests/fixtures/gpu/`. An fp16 lane with a cosine
  below 0.999 on any chunk is refused. `semlith doctor --gpu` runs the same check
  on every lane the machine has and prints the device, the variant, the lowest
  cosine of the 32 and the chunks/s. On the M1's Metal, WebGPU scored cosine
  1.0000 against CPU fp32 on all 32 chunks, and the CPU int8 lane scored
  0.9851.
- Only the daemon uses GPU lanes. `semlith index` in a terminal and the
  retrieval harness run on the CPU alone, which keeps their results
  reproducible (#88).

With the default settings, CPU and WebGPU, a portal run through the service
indexed the pinned corpus at 36.8 chunks/s, median of three interleaved rounds:
1.52× the unsorted CPU path of the same binary, with the card showing `GPU
22.4/s · CPU 11.6/s`. The two lanes share the M1's four performance cores, so
neither reaches the rate it has alone (50.6 and 29.1). A GPU lane now keeps two
batches queued, because the writer used to hand it the next one only between
its own CPU batches; that alone took a hybrid run from 25.8 to 31.6 chunks/s.
A store embedded by both lanes holds int8 and fp16 vectors side by side, which
agree at cosine 0.987. The sealed split of 30 questions, CPU lane alone, median
of three: all int8 24/27/29 at hit@1/3/8, the 0.25.0 figures exactly; all fp16
25/27/28; half and half with int8 queries 25/27/28; half and half with fp16
queries 25/26/28. The mix is within one question of all-int8 at every k, so
mixing is allowed and queries stay int8. All 11 identifier questions stay in
the top three in every arrangement.

**A reader panic fails one file, not the store.** `raw_text_tag` sliced a
`str` at a byte offset, which panicked on a multi-byte character directly after
a four-letter tag (`<abbré`). That panic killed the store's writer thread. The
function now compares bytes. The index pass also catches a panic during one
file's extraction and reports that file as `failed` with the panic message. A
writer thread that does exit sets `watching` to false, and `/api/stores`
reports why in `stopped_because`.

**The hybrid-core thread count covers Linux and Windows.** On Intel hybrid
CPUs, the default thread count is the number of performance cores. Linux reads
it from `/sys/devices/cpu_core/cpus`, and Windows reads the cores in the
highest `EfficiencyClass` from `GetSystemCpuSetInformation`. Any other machine
keeps `available_parallelism`, as before.

**Fixed.** Concurrent `POST /api/index` requests for a new folder could answer
409 with `SQLITE_IOERR_SHORT_READ` or "duplicate column name" (#132). Store
creation is now serialised, and a store the daemon already serves is reused
rather than opened again. Opening a store retries a busy or short read for up
to 2 seconds. Schema upgrades run under the write lock. `registry.json` and
`settings.json` are written through a temporary file unique to each save,
rather than one per process that concurrent routes overwrote.
`tests/doctor.rs` closes its fake client before running it, so Linux can no
longer fail the test with `ETXTBSY` (#135).

**Fixed, found while building this release.** On Linux the watcher counted its
own reads as changes: every file the index pass opened raised an inotify
`IN_OPEN`, which queued the file again, so an idle store kept re-reading its
folder and spent 3 to 6 seconds of CPU a minute doing nothing. Access events
are no longer changes. A stopped run's queued watcher events are dropped with
the run, where before the watcher re-indexed what the stop had just undone and
a stop with the delete box could time out waiting for it. `/api/stores`
reported zero files and chunks when the semlith home was reached through a
symlink, because the first fleet opened stores under a path the registry did
not use. Deleting a store now removes its registry entry before announcing the
change, so a page re-reading the store list on that announcement no longer
sees the deleted store. `tests/setup.rs` ran `setup --yes` without
`--no-service` and replaced the developer's own login service with a temporary
binary; those calls now pass `--no-service`, and `service install` refuses a
binary under the temporary directory.

**The Privacy route lists every download.** `/api/privacy` returns a
`downloads` list. Each entry gives what is downloaded, where from, its size,
when it happens and whether it is already cached. The list covers the
embedding model, the WebGPU plugin with the fp16 model, and the CUDA pack.
`--airgap` refuses all three unless they are already in the model cache.
Search through an idle daemon costs what it did. Measured side by side on the M1
over one 6 993-chunk store, three rounds of twenty searches through
`/api/search` with half a second of idle before each, so every search carries
its own priority lift: 0.27.0 402.0 ms, 0.28.0 401.9 ms at the median. The
37.9 ms in the 0.25.0 notes was taken in-process by `tests/measure.rs` on a
quieter day, not through the daemon, so it is not the comparison here.

### CI

A push that changes only prose, and a draft pull request, skip the slow lane:
the GPU and CUDA jobs, the release suites and the mixed-vector harness. A push
is compared with the previous head only when that head's run finished green, so
a run cancelled by the next push never lets code through untested. The slow
lane itself runs in parallel. Each release suite has its own macOS runner and
each harness run its own Linux runner, which cuts the longest job from 68
minutes to the longest single suite. `native-smoke` builds the binary once per
operating system and runs the portal check, the smoke harness and the browser
drive side by side, down from forty minutes in a row. The models are cached per
digest, `check` no longer links a second release binary, and `native-smoke`
cancels a run a newer push has replaced.

## [0.27.0] - 2026-09-23

### The portal drawn the way the design draws it, and reports that write themselves

0.26.1 made the portal's *structure* agree with the v4 design. What it did not
do is make its *content* agree: Reports was a stub against a six-section design,
Impact never drew its canvas, the ledger's bottom collapsed under a shared flex
rule, the body-copy class ran one and a half pixels hot on every page at once,
and a row of pressed chips read as tinted text rather than as six controls.

**`semlith start` against a store a daemon already holds is no longer an error.**
On a machine where the daemon starts at login this fired on the most ordinary
command there is, and printed an anyhow chain for something that had not failed.
It now says which store, names the holding daemon's pid, port and version, prints
the portal's full URL with its token on a line of its own so a terminal makes it
clickable, and exits 0. Only a *live, answering* daemon named by a valid discovery
file takes that path: with no daemon, a stale discovery file, or one naming a dead
port, today's error chain prints unchanged and the exit code is still non-zero. A
multi-store `start` serves the free stores and names the held ones.

**Reports schedules itself.** A schedule is a report the daemon writes on a
cadence, to a directory you name: report type, window, scope, format, toggles,
cadence, destination. It lives in `~/.semlith/schedules.json`, its own file beside
the registry rather than a section of it, so a schedules file somebody's editor
truncated costs them their schedules and not every store on the machine. The
cadence is stored as an interval in seconds, so the three chips on the page are
shortcuts over a number rather than the whole vocabulary. A daemon restart loses
nothing. Two schedules never generate at once, a schedule due while its store is
still indexing waits rather than reporting on a half-written index, and a
destination that has gone away — deleted, renamed, on a volume that is not
mounted — is recorded and shown rather than silently skipped, which was the worst
available outcome. `semlith schedule list|add|remove|set` reaches the same
schedules the page does.

**Reports is the page the design specifies.** The builder gains the `Window` and
`Scope` chip groups it has never had, a fifth format, and the three toggles; the
preview gains `Save to disk` and a meta line that states rows, size, format and
signature; and the `Retrieval savings`, `Names that mislead` and `Written
reports` cards are built. The CLI block moves out of the builder into its own
card. Where the design's mock and real data disagree — a `for whoever approves
the spend` card priced against a model this binary does not price, a cadence
chip for a git commit nothing hooks, a `schedules.toml` crontab that is neither
TOML nor a crontab — the real thing is drawn and the difference recorded.

**Two of the builder's three toggles do what they say.** `Hash the query text`
replaces every query with a digest of it *wherever a query reaches the document*,
not only in the table the toggle sits above — the who, the when, the tool and the
token counts all stay. `Attach retrieved excerpts` unrolls the access report's
session lines into the individual retrievals behind them, to a ceiling: a session
row says an agent asked forty times, and an auditor's next question is which
forty. The third, `Sign the report`, is drawn disabled and says what it is waiting
for. Signing needs a key, and where that key lives, how it rotates and what a
reader checks it against are decisions this product has not made; a switch drawn
as though it worked would put a promise on the page that the file does not keep.

**A fifth report format: PDF**, typeset from the same block structure the other
four render rather than printed from the HTML, by a pure-Rust writer that adds no
native build dependency and no runtime browser.

**`/api/report` takes a window and a scope.** It read a `store` parameter and
threw it away, so a request asking for one store of six got all six with nothing
saying so. `scope` is that filter, `store` is kept as its alias, and `window`
narrows to a day, week, month or quarter. Three of the five reports have no date
to narrow by and say so under their title rather than printing a span they did not
apply. A request naming neither is byte-identical to 0.26.x. `semlith report`
takes `--window`, `--scope` and `--format pdf`.

**Impact draws the canvas its caption promised.** The right column of that page
was a large empty area. It now carries a reverse-reachability canvas above Path
finder and Trace, drawn by the same force simulation the Graph page uses: the
subject selected, everything that reaches it around it, nodes that move, can be
dragged and carry the Graph page's hover card — hops, file and line, what they
reach through and with what confidence. The reached set and its files are tables
now, one group row per hop, instead of columns that wrapped. The `Changing` row
and the three figures move into a card at the head of the left column, where the
design has them, instead of two unboxed bands across the page. A label near the
edge of either canvas no longer runs out of the frame: the bound is half the
node's own measured width, not a margin sized for a dot.

**Index and Inside the index are two pages**, as the design draws them. Index
carries the controls that start and watch a run. Inside the index carries what
the corpus is — lines of code, words, the language mix by line, the shape of the
code, the indexing span, chunks by month, graph health and the vectors themselves
— measured from the store each time the page opens, and saying on the page where
what it can measure differs from what the design prints. Building it found that
the recorded query time read a column called `ms` where the column is `micros`,
so a store that had answered hundreds of queries said it had never been asked one.

**Session replay looks like the design in all three places it appears**: a dashed
panel on the ledger when it is off, with a button that goes to Privacy; a timeline
of one row per answer when it is on, carrying what the answer cost and what the
agent did next; and a switch on Privacy whose status line names the state it is
in rather than the state pressing it would reach.

**One hover card, everywhere.** Every hover in the portal — the Graph and Search
canvases, the Impact canvas, the language mix, the month chart, the edge tiers —
is the same card built by one function, in the design's measurements, and it
follows the pointer as the Graph canvas's always did. Keyboard focus still hangs
it off the focused element, which has no pointer to follow.

**One unreadable store no longer takes the readable ones down with it.** A store
whose database could not be read made every route that aggregates across stores
return `500 disk I/O error`, blanking Graph, Search and Files, with a message that
named neither the store nor the fact that the others were fine. They answer from
every store they can read now and return the rest as a `failed` list carrying the
store, its path, the whole error chain and a runnable remedy; the page draws what
the healthy stores returned with a notice above it naming what is missing. A
request scoped to a store that cannot be read still fails, because there is no
partial answer to give.

The readability probe is one indexed row out of each of the two large tables,
not a row count. The obvious probe is `stats()`, and `stats()` is three full
scans: measured at 2.65 ms against 0.24 ms on a 10 390-chunk store, growing
linearly, on a path that every search takes. It is not weaker for being cheaper
— what it has to catch is a database that opened and cannot be read now, and a
btree descent into a page that is no longer there fails exactly as a scan would.

The fix is not where the issue said it was. `with_fleet` is not the shared point
— Search and Files never go through it, because they need the fleet mutably — so
a guard there would have fixed neither. Every aggregating read selects its
members through one of two functions in `fleet.rs`, and that is where the probe
lives, which covers seventeen routes including every sibling the issue does not
name. The notice carries no button: the remedy is `semlith drop`, and a one-click
drop beside what may be an unplugged volume is how somebody loses a store they
could have had back by plugging it in.

**Pages scroll to their end.** `.view > *` set `flex-shrink: 0` and `.scroller`
put it back at equal specificity and later in the file, so on any page whose
content overflowed one child absorbed the whole overflow: the page stopped
scrolling and the scroller was crushed toward zero. It is fixed in the shared rule
— five pages put a `.scroller` directly under `.view` — and every page now ends
with the design's 44px floor under its last card instead of 24px.

**Controls read as controls.** The pressed chip takes the design's ink fill
instead of a blue wash, and stops changing font weight on press, so a chip row no
longer reflows when one is picked. `.button.ghost` — no background, no border,
muted text, and no counterpart anywhere in the design — is gone, and all fourteen of
its call sites take the secondary shape. The Impact page's two toggles come up from
11px mono at roughly 17px tall to the design's chip shape. Nothing in the portal
renders with neither a background nor a border at rest.

**Two columns become one on a phone.** `.grid.two` held both of its tracks at
every width, and its first track has a 320px minimum that cannot be honoured at
390px: the browser kept two columns and gave the second whatever was left. On
Reports that was about thirty pixels of preview setting one character per line.
About had the same defect and nobody had looked at it on a phone.

**Every page's panels are in the design's order.** All thirteen were walked
against the reference. Four already agreed and one — Doctor — has no design
counterpart at all, so the whole page is this project's own. Five were
interleaved: the ledger had its recording-off notice second from the bottom, so
a ledger recording nothing said so after everything it had failed to record;
Agents had four unrelated cards between the endpoint note and `Connected`;
Privacy had two between the promise and the check; Stores put four stacked
pickers between the page head and the numbers; and Inside the index had the run
cards fifth on a page whose whole point is watching a run.

**Scroll position survives a live repaint.** The ledger and the Stores table
redraw themselves as rows arrive, and the code that preserved the reader's place
across that redraw read `.scroller`, which never scrolls — `.view` carries the
overflow. It read 0 and wrote 0 back, returning the reader to the top every time
a row landed.

**Code blocks lose the fade.** A 28px right-edge mask stood on `pre.code` to say
"the line continues"; every block that class draws is a command you are meant to
select and copy, and the fade made its last characters unreadable.

**The type scale is the design's.** `.subtitle` carried nearly every muted
explanatory line in the portal at 14px against the design's 12.5px — one class,
and the most visible drift in the product. The design has three sizes for it and
all three are now expressed. The pass is symmetric: the shapes the design draws
*larger* are corrected too. Every declaration that moved is listed with its before
value, its after value and the design line that sets it; three the plan asked for
turned out to have no design line behind them and are recorded as not done, with
what the design actually says.

**Three layouts that fought the page.** The corpus page's new rules redefined
`.kv`, `.dot` and `.chips` globally: the Agents page's setup steps stacked and
centred, and the Privacy rule lights turned grey. They carry their own names now.
On Agents, `This machine` sits under `Tools exposed` and the registration card is
full width; on Privacy, `What is already stored` sits under `Verify it yourself`
and `Rules` spans the page, three abreast, instead of a narrow column several
screens tall. A two-column grid with cards after it no longer grows into a tall
window's spare height and pushes them a screenful down.

**The Stores page notices a root folder that has gone.** Deleting a store's
corpus writes nothing to any store, so the counter the page polls stood still and
the `root missing` badge appeared only on the next navigation. `/api/changes`
now compares which roots are on disk against the last poll — a `stat` per root, a
handful a second while a page is open — and moves the counter when one goes or
comes back.

**A saved limit is called saved on every branch.** The machine-limits panel
dropped the word from its explanation whenever the saved value sat above what the
machine would derive, which is exactly when free memory is low and someone is
trying to work out whether their setting took effect.

**About loses two blocks.** The `MCP revisions` row states a wire contract an
agent settles in its handshake and a person never acts on. The models table is a
forty-eight-row catalogue of which any machine has fetched one. `semlith models`
still prints the full list and both routes still answer; this leaves `/api/models`
as the one capability with no portal view, argued in `tests/portal.rs` and recorded
in `docs/compatibility.md`.

**The retrieval harness gains an image class.** Issue #122 — a source file
outranking an actual red circle for "a red circle" — survived a whole retrieval
release because nothing the release measured could see it: the pinned corpus holds
no images. The class has a second pinned corpus of its own, so the first one's hash
does not move and every figure read against it still reproduces. Eight questions;
seven reach their picture at rank 1 and one does not, which is left failing and
named rather than rewritten until it passed.


## [0.26.1] - 2026-09-21

### The portal, opened beside the design it was built from

0.26.0 shipped the v4 design's structure — its tokens, its thirteen pages, its
two nav groups — but the result was never driven end to end in a browser
against the reference file. This release is that pass. Every page was opened in
a real browser at seven widths in both themes, every control on every page was
clicked, and what follows is what that found.

**The first-run screen is complete.** It now carries the version beside the
mark, all four of the design's steps rather than three, the sentence that says
queries are recorded to a local file in that store and never leave the machine,
and a way to adopt a store that already exists — on the one screen whose whole
job is getting a first store open. Its footer names the address *and the port*
actually bound, because "loopback only" is a claim the reader cannot check
without the port. "Skip for now" lands on Stores, which is the page it is
skipping ahead to, rather than on About.

**The menu is four groups again.** v3 grouped the pages Workspace, Explore,
Operate and Account; v4 flattened that to two groups of six and seven, which
is one long list with two headings in it rather than a menu. The thirteen
pages are unchanged and so is their order within each group — what came back
is the grouping, with *Explore* holding the three pages you ask questions of
and *Machine* holding the two that describe what you are running, in place of
v3's *Account* and the licence page a free binary does not have. The Impact
and Retrieval ledger marks are v3's too.

**The routes the design draws between pages are there.** "See what is actually
inside the index", at the foot of the Stores table, which is the question that
table raises and never answered. "Build a report", in the Retrieval ledger's
header. "Chunks it lives in", beside "Blast radius" on the Graph rail, so
reading the text of a selected symbol no longer means retyping its name into
Search. And "Replay first-run screen" under the daemon card: without it, that
screen was reachable only by emptying the registry.

**The Graph page's right column was painting over itself.** The Map's own
height — one row per community — shrank the selection rail above it to a few
pixels in the flex column, and the rail overflows visibly by design, so a
selected symbol, its callers and its callees rendered straight over the map
underneath, with the rail's buttons stranded at the bottom of the page.

**Reports is the page the design draws.** One picker of five reports, a builder
for the one chosen, and the preview it produced, with Copy and Export on the
preview's own bar. It was five cards each carrying its own Generate and its own
row of four format buttons — twenty-five controls for five reports, above a
preview that could have been about any of them.

**`--model opus_5` priced at Sonnet 5 and said so.** The report generator
matched a model by its display name only and fell back to the first price on no
match, so a slug was accepted, ignored, and the resulting figure in money was
labelled with the wrong model. Model names now resolve however they are
punctuated, and a name this binary does not price is refused by `semlith report`
and by `/api/report` with the three that would have worked.

**The browser's own paragraph margin was a second spacing system.** Blocks
written as a `<p>` carried 13px above and below on top of whatever gap their
card already set, and blocks written as a `<div>` carried none — so the same
note sat differently on two cards for no reason anybody had chosen.

Also: the About page states which MCP revisions this binary speaks and the
licence it ships under, and its 46-language table is full width under the two
columns rather than inside one, which was cutting the model table beside it off
mid-row; the daemon card says whether the ledger is recording; Impact lays its
answer beside the path finder and Trace rather than stacked a metre wide; the
Cloud page is held to the design's measure and its reasons are a title over an
explanation; Privacy carries the fifth verification step, the one that reads the
ledger as what it is — a table in a file on this disk; the cards on Inside the
index are as tall as what they hold; a store's roots on a phone are truncated
from the front rather than broken into eight-character pieces down the cell; a
page header on a phone puts its buttons after the sentence that says what the
page is, not between it and the title; and the Stores strip says "read by 1
reader".

### Documented

`docs/portal.md` gains the three pages 0.26.0 added and never documented —
Impact, Reports and Cloud — and its page order, its navigation table and two
headings now match what the sidebar says.

### Gated

`tests/drive` gains a `6.x` block: the first-run screen's contents, each of the
three new routes, the About facts, the daemon card, the Reports picker and
preview, and two sweeps that had no gate before — every page at seven widths
with no horizontal scroll, and every page read for console errors.

Nothing in the retrieval path, the index writer or the graph extractor changed,
and the 0.25.0 figures reproduce.

## [0.26.0] - 2026-09-20

### The whole portal, free, in the binary

Thirteen pages, no plan, no key, no lock and no price. Everything the v4 design
draws now renders from your own store, and everything under it answers from the
terminal and over MCP as well — three new commands, three new tools, and a page
for each.

**Impact.** The graph read backwards: from a symbol, every caller and every
file that reaches it, breadth first to a hop limit, each edge carrying the
support class the store already recorded. `semlith impact`, `semlith_impact`
and a page of its own. This left the free product in 0.13.0 to be sold and
never was; the monetization hold of 2026-09-15 made the binary free whole, so
it is back with no key of any kind.

**Trace.** A chain turned into evidence: the answer sentence, the hops, and one
supporting source line per hop, each marked a supporting fact or a candidate to
corroborate, with a control that copies the block for a review. `semlith trace`,
`semlith_trace`, and the panel. Nothing re-walks the graph — it reads the chain
`semlith path` produced, so the two cannot describe one path differently.

**The path finder, drawn.** `semlith path` has answered from a terminal since
0.14.0 and had no page. It has one now, with the seams, the `Prefer verified
edges` and `Strict` toggles, the refusal that names the rule, and the
hypothesis line on a chain that is one.

**Map.** The store's subsystems as a list: label, member count, three hubs with
file and line, and the strongest edge out of each. Label propagation over the
settled `calls` and `imports` edges, seeded by name order and capped, so the
same store gives the same communities twice. No new dependency, no model, no
second picture beside the canvas.

**Inside the index.** The Index page is now what the design calls it, and
carries the language mix, chunks by month indexed, and Graph health: call edges
by support class as one bar, the top unresolved call targets, how many names
carry several definitions, and how many languages carry edges — read from the
counts `semlith stats` reports rather than recomputed, so the page and the
terminal cannot disagree.

**The ledger, session by session.** A table of every agent session: when it was
last seen, who it was, how many reads, net tokens after refunds, what that
would cost at a model you pick, and the tier of the figure. Filters by client
and tier, sort, pagination, and export as Markdown, CSV or JSON of exactly the
rows on screen.

**Session replay.** What the agent did after each answer — read the whole file,
grepped anyway, or edited — read from this machine's Claude Code transcripts.
Off until the Privacy page turns it on, because those files belong to another
program, and nothing it reads leaves the machine.

**Reports.** Five, generated here: retrieval savings, AI access audit, change
brief, index health and knowledge gaps, each as Markdown, CSV, JSON or
print-styled HTML. `semlith report` and `semlith_report` write the same bytes
the page exports. PDF is your browser's own print of the HTML; no PDF writer
ships in the binary.

**Cloud.** One page describing an optional hosted service, in its
not-connected state and nothing else. This binary has no cloud command and
opens no connection to any host.

### Four defects, all of them older than this release

- **#122**, and this one had survived a whole retrieval release: a query
  describing a picture ranked a source file above the picture. The image list
  was fused on the flat curve while a question's vector list is steep, so a
  confident CLIP match could not reach a passing text chunk's score however
  well it matched — measured at 0.049180 against 0.093317 on the four-shape
  fixture. The image list is now steep for every shape and the confidence rides
  in the weight, which leaves an unconfident image scoring what it always did.
- **#120**: `POST /api/index` recorded whatever path it was handed as a root of
  the store *before* the run applied the boundary, so the refusal that
  `docs/security.md` has promised since 0.20.0 could never happen. The boundary
  is read first now, and a request naming no store indexes the path into the
  store `home::resolve` picks for it rather than into whichever store happened
  to be writable.
- **#121**: a forwarded `semlith_index` reported a skipped count with no
  reasons while the same call answered in process named every one. One call in
  two places may not say two different things about it.
- **#124**: a repair note printed its backticks as characters. Fixed where the
  string is written, so the terminal stops printing them too.

### Numbers

Nothing in this release touches the retrieval path, so the 0.25.0 figures were
re-measured on this binary rather than restated. Three runs on the
sealed thirty, median of three, spread zero:

| | 0.25.0 | 0.26.0 |
|---|---|---|
| hit@8 | 29 / 30 | **29 / 30** (96 %) |
| hit@3 | 27 / 30 | **27 / 30** (90 %) |
| hit@1 | 24 / 30 | **24 / 30** (80 %) |

Every identifier question in the split is in the top three — 11 of 11, which
is how many the sealed thirty holds; the 0.25.0 record said 12 of 12 and no
question file has changed since, so that figure was wrong rather than this
one. Wrong-yes is 0. By class at k=1 / k=3 / k=8: concept 7 / 10 / 12 of 13,
identifier 11 / 11 / 11 of 11, multi-hop 6 / 6 / 6 of 6.

`tools/list` is 5 840 bytes, about 1 460 tokens, for sixteen tools — against
4 473 bytes and about 1 119 for thirteen.

Performance, measured on the reference laptop with the scale test run on its
own: warm query p50 **13.6 / 13.3 / 141.4 ms** at 700 / 7 000 / 70 000 chunks,
peak resident memory while indexing 246 MB, idle resident memory 151 MB at
700 chunks and 150 MB at 70 000 — flat across a hundredfold corpus, which is
the promise that opening a store loads no vectors. Searching grows instead,
by 241 bytes per chunk. The idle watcher costs 0.01 s of CPU over 60 s and an
edit becomes searchable in 1.29 s.

Run the measure suite the way `cargo test` runs it by default and three heavy
tests share one process: the same 7 000-chunk query reads 13.3 ms alone and
47.2 ms beside the others, and two resident-memory assertions fail on the
contention rather than on the code. Every figure above was taken with
`--test-threads=1`.

The tool list an agent pays for once per session grows with the three new
tools, and the gate on it moved from 1 120 tokens to 1 600. The Agents page
states what this binary's own list measures rather than a number written down
when it was last checked.

## [0.25.0] - 2026-09-20

### The right span, measured

The sealed thirty, scored once by the release binary at completion, median of
three runs with zero spread, beside the previous release's binary on the same
split and the same corpus:

| | 0.23.0 | 0.25.0 | 0.25.0, `SEMLITH_RERANK=on` |
|---|---|---|---|
| hit@8 | 28 / 30 | **29 / 30** | 29 / 30 |
| hit@3 | 27 / 30 | **27 / 30** | 28 / 30 |
| hit@1 | 25 / 30 | 24 / 30 | 24 / 30 |

Identifiers are 12 of 12 in the top three and wrong-yes is 0, both asserted by
the run rather than read off it. The gate this release was held to — hit@8 at
least 27, hit@3 at least 26 — is met by the shipped default and was not
re-baselined. The aim stated at planning was 30 of 30 at k=8; it came one
question short, and that question is `concept-portal-parity`, whose answer is
spanned in `AGENTS.md` and which the ranking still does not return.

hit@1 is one question below the previous release. It is stated rather than
gated because on a concept question it measures the span file: several chunks
answer correctly and only the spanned ones score.

### The audit, which is most of the number

Before any ranking change, every question that missed at k=8 and every
near-miss whose first hit was unspanned was read by hand: twenty-four in all.
Eleven were answered correctly by a chunk no span covered — `docs/models.md`
says "a query about a picture goes through CLIP's own text encoder" for the
question that asks exactly that, and `src/lock.rs`'s module doc states the
advisory lock for the question about two indexers — and thirteen spans were
added. Nine were real ranking failures and gained nothing. Four could be read
either way and gained nothing, because a span added to buy a hit is a hit
bought from the measuring stick.

Each decision is recorded on the question with the number of spans it added,
and the harness fails if a question marked correct-but-unspanned gained none.
The sealed thirty were redrawn from the audited set with a new seed, and the
draw now lives in the harness with a test that fails if `split.yaml` is not
what the seed produces.

### Rescoring, and why it is off

There is a rescoring stage now: a local 37 M-parameter cross-encoder, int8,
Apache-2.0, pinned by digest, that reads the query and a candidate **together**
— which fusion never does, since fusion compares positions — and whose order is
fused with the fused one, so a candidate has to be liked by both.

It is off unless `SEMLITH_RERANK=on`, and the reason is the measurement beside
it: a search over one store takes **8.2 ms**, and **132.2 ms** with the stage
over twelve candidates. What that buys on the development seventy-seven is two
questions at k=1 and one at k=3. Worth having when one answer matters more than
a tenth of a second; not worth making every agent's every search sixteen times
slower by default. `semlith setup` fetches the model so that turning it on
never pauses a query, and `stats` and `doctor` say which ranking answered.

### What was tried, and what was kept

Every mean is a pair: three runs a side, one binary, `git diff -- src/` clean
between them. On the development seventy-seven, in the order they were tried:

- **Code chunks carry their definition** — the enclosing signature and the
  first line of its doc comment, in front of the text at embed time and nowhere
  in the stored bytes, the way a Markdown chunk already carries its heading
  path. 65 → 66 at k=8, 62 → 62 at k=3, 54 → 51 at k=1. **Kept.**
- **A cross-encoder writing the order outright** — 59/67/71 → 59/67/71. It
  moved sixteen questions and gained nothing: rank 7 to rank 1 for one, rank 1
  to rank 6 for another. **Not kept.**
- **The same cross-encoder fused with the fused order** — 59/67/71 →
  **61/68/71**. **Kept, behind the switch above.**
- **A deeper candidate pool for questions**, 32 → 50 — identical at every depth
  on the 51 questions both runs scored, and four questions slightly worse.
  **Not kept.**
- **Normalising spellings before comparing a hint against a path** — five more
  call edges of 6 930 settled, no question moved at any depth. **Not kept.**

### The rest

`semlith stats`, `semlith_stats` and one table on the portal's Index page state
what the graph covers per language: files, files whose parser gave up,
definitions, call edges by support class, and call targets no definition
satisfies. An absent edge and an unparsed file are different problems and a
single store-wide percentage hid both. A test reads the CLI and the tool over
one store and fails if they disagree.

`semlith brief` carries one span of text rather than three: 2 209 tokens per
answered question against search-then-read's 724 becomes **1 112 against 725**,
at 1.00 calls against 2.54.

`semlith doctor` now names the key that actually holds a disabled server rather
than the documented spelling of it — the defect that hid a silently absent
server on the reference machine for a third time, because the first thing
anybody does with that message is search their configuration for the key it
names.

The six daemon index-run tests of issue #118 pass: five asserted a streaming
contract the daemon replaced in 0.20.0, and the sixth found a real fault — a
forwarded `semlith_index` dropped the refusals the in-process server names, so
an agent was held to a boundary it was never told about.

### Faster, measured beside the release it replaces

Both binaries on the same laptop in the same run, median of twenty searches,
one test thread:

| chunks | 0.23.0 | 0.25.0 |
|---|---|---|
| 700 | 20.5 ms | **16.2 ms** |
| 7 000 | 46.9 ms | **37.9 ms** |
| 70 000 | 362.4 ms | **159.1 ms** |

The pair matters more than either number: the 6.5 / 13.7 / 129.9 ms the 0.23.0
record states were taken on a quieter machine, and this laptop is about three
times slower today for both binaries. Measured against each other rather than
against a figure from another day, the release is faster at every size. Peak
memory while indexing stays under 240 MB at every size, an idle watcher costs
0.00 s of CPU over 60 s, and an edit on disk is searchable in about 2 s.

A reader holding three stores costs **1 MB** per extra store beyond the first,
against 123 MB before the cross-encoder was made one per process.

### Upgrading

A store written by an earlier release is re-chunked and re-embedded by the
first full index pass, because what the model is shown has changed and a store
half embedded each way ranks its own files unevenly. The run says why it is
doing it. Nothing you indexed is touched, and the store format moves to 4; an
older binary refuses a format-4 store by name rather than misreading it.

## [0.24.0] - 2026-09-19

### The number, and the defect the number found

`semlith ledger --verify` now prints what the ledger adds up to beneath the
chain result, and the README carries a savings paragraph again — the first since
0.17.2 removed the double-counted one, and only because it is now measured.
Asking `semlith brief` all 107 questions of this repository's own retrieval
harness against a store of `src/`: 3 982 tokens per answered question is what
the agent was sent, 105 132 is what reading the 4.1 files those answers named
would have cost whole. 26×, at 100 % coverage, counted by the store's own
tokenizer. It is an upper bound and says so.

Measuring it found the defect that made it worth measuring. `semlith brief` at a
terminal, and the portal's Brief view, both recorded every answer as a retrieval
that found nothing: the ledger recovers the files an answer named by reading
them back out of the rendered reply, and both of those hand it JSON instead. The
first run of this paragraph's own measurement read *saved 0 tokens over 0 of 107
retrievals, coverage 0 %* — for the one command 0.23.0 exists for. A brief knows
which files it named; it is asked now rather than parsed. Any 0.23.0 ledger
holding CLI or portal briefs has under-counted them, and re-running the query is
the only way to correct rows that are, by design, not rewritten.

### The graph reads as a graph

Three things were wrong with what a freshly indexed project drew. The page
opened on the busiest symbol, which in any codebase is its most *reused* name —
`new`, `len`, `get` — earning its degree from forty unrelated callers the
extractor could only match by spelling, so the first thing anyone saw was a star
of dashed `inferred` lines between functions with nothing to do with each other.
The opening symbol is now the one with the most edges the extractor actually
resolved, and a name defined once in the store beats a name defined forty times
however busy it is. When the node budget cuts a neighbourhood — and on a hub it
always does — the resolved edges are drawn and the spelling matches are the ones
left out, rather than whichever sorted first.

The store chips scoped the canvas and not the panel beside it, so a symbol
defined in two open stores listed both stores' callers under a chip naming one
of them: the rail contradicted the picture next to it. It is scoped to the same
stores now.

And a view where nothing is connected says so. It is a real state — a language
semlith parses for definitions but not yet for calls, or a scope holding both
ends of no edge — and a field of unconnected boxes with no explanation reads as
a broken page.

### A corpus is the project, not its dependencies

The walk carries a table of generated and vendored directories of its own, for
every language semlith supports. `.gitignore` was the only thing standing
between a store and a dependency tree, and it is a statement about what is
*committed*: it is absent from a folder somebody downloaded rather than cloned,
it is absent where `npm install` ran outside a repository, and where a user
keeps `node_modules` in their global gitignore the walk cannot see it at all. A
Node project indexed under any of those three swallowed its whole dependency
tree — tens of thousands of chunks nobody asked about, and as many graph nodes
with no edge into the project's own code, which is what a field of unconnected
dots on the Graph page actually was.

A name that is never somebody's own source — `node_modules`, `__pycache__`,
`.venv`, `.gradle`, `DerivedData`, `.dart_tool`, `_build` and the rest — is
stepped over outright. A name that often *is* somebody's own — `target`,
`build`, `dist`, `out`, `bin`, `obj`, `vendor`, `deps` — is stepped over only
when the manifest that generates it is sitting beside it, so a project with a
hand-written `build/` and no build file keeps it. `SEMLITH_DEFAULT_IGNORES=0`
turns the table off whole.

The index run names every directory it stepped over, rather than counting the
files inside one: pruning the subtree is the point, and counting what is in it
would undo the saving in order to report it. An existing store drops what it
already holds on its next index pass; nothing needs migrating.

### One skill, installed once and linked everywhere

The binary carries an Agent Skill named `semlith`, in agentskills.io format, and
`semlith setup` writes it to `~/.semlith/skills/semlith/` and links that one copy
into every user-level skill directory a documented client reads — the
cross-client `~/.agents/skills`, and Claude Code's, Qwen Code's and Kiro's.
Canonical plus links rather than a copy per client: removing the canonical
directory removes all of them, and a link that has gone stale is reported rather
than silently left behind.

`semlith setup --register-all` also writes the short always-on rule block into
the user-level rules files semlith knows a path for, between markers of its own
and with a backup beside each file first. Nothing outside those markers is read
or written, and a second run replaces what is between them rather than appending
again. For a client whose rules file semlith does not know — Cursor and Copilot
keep theirs in their own interface — `doctor` prints the block to paste.

`semlith doctor` now reports, per client, whether the skill is linked, whether
the hook is present, and whether the rule block is there, in four states each:
linked, absent, stale, or paste needed. The portal's Doctor page shows the same
states from the same computation, beside the registration it already showed.

The MCP `initialize` result carries the `instructions` text `server/discover`
has sent since 0.20.0. Every client still on a 2025 revision — which is most of
them — never calls discover, so until now the sentence saying what this server
is for reached only the clients that needed it least.

Gemini CLI is not part of this: its MCP registration is unchanged, but no skill
link, rule block or hook is written for it, because none was ever run against a
live Gemini CLI and a client whose hook was never exercised is not evidence.

### The agent is steered, not only taught

`semlith hook` answers one `PreToolUse` event. When a registered store holds
the file a client is about to read whole — or the tree it is about to grep — it
adds one line naming the `semlith_brief` or `semlith_read` call that answers the
same question, and otherwise it says nothing at all. It decides from
`registry.json` alone, so a file no store holds costs one path comparison, and
it never sends a permission decision: answering `allow` would approve a read the
user's own rules were about to be consulted about. `--strict` refuses the first
qualifying read of a session and then reverts to the line.

Each whole-file read it sees becomes one ledger row — kind `raw-read`, the path,
what reading it whole cost, the client and the session — chained like every
other row and uncredited, because semlith answered none of it. That is what
makes Refunds a measurement rather than an estimate: until now the ledger
counted only the questions semlith was asked, which leaves out every one it was
not. The row goes through a running daemon or not at all; the hook never opens a
store from inside a client's tool call, and `--no-ledger` and `SEMLITH_LEDGER=0`
stop these rows exactly as they stop the rest.

### Every search filter negates

A leading `!` on a `--path`, `--ext` or `--lang` value — and on the `path`,
`ext` and `lang` fields of every MCP tool that takes them — excludes instead of
including. Exclusions apply after the inclusions of their own kind, so
`--path 'src/**' --path '!src/vendor/**'` is everything under `src` but the
vendored tree, and an exclusion written on its own is everything except.

A filter that admits no indexed file now says so in one sentence wherever it
happens — the terminal, `semlith_search` and `semlith_brief` — rather than in
three wordings on the commands that had a check and silence on the ones that
did not. The README's "no way to express not this path" limit is gone with it.

## [0.23.0] - 2026-09-19

An agent asking semlith a question used to spend four round trips on it: search,
read the span, ask what calls it, read those. Three of them re-established what
the first already found. `semlith brief` answers it in one.

### One call instead of four

`semlith brief "<question>"`, `semlith_brief` over MCP, and a Brief view on the
portal's Search page — the command, the tool and the view in one release. Each
returns the spans a search would find, the text of the top ones, and the
resolved callers and callees of the symbols those spans sit inside, one hop each
way, every part labelled with the ranked list or the edge that found it.

The whole assembly is fitted to a token budget the caller sets, counted with the
store's own tokenizer, defaulting to 4 000. Locators are bought first, then the
one-hop edges, then the text of the top three spans — so a small budget drops
text from the bottom of the ranking up and says what it dropped, rather than
erroring or cutting a span in half. The best-ranked locator is the one thing a
budget cannot drop, and its cost is reported as `floor`.

Measured on the pinned corpus over the questions both paths answer: **1.00 calls
against 2.61**, at 1 934 tokens against 696. One call instead of several, at more
tokens — a brief carries the one-hop neighbourhood that the search-then-read path
never asks for, and the number is stated as measured rather than reframed.

Nothing here reaches past one hop.

### A symbol has a past

A re-index no longer simply deletes the definitions of a file it is about to
rewrite: it copies them into `symbols_past` first, stamped with the content hash
they were true for. `semlith symbol --history` and `semlith_symbol` with
`history: true` answer what a definition used to be.

Additive, like the 0.12.0 graph tables, so the store format does not move: a
store written by 0.22.0 opens unchanged, is not migrated by opening, and starts
keeping history at its next index pass. Nothing prunes it in this release.

### Retrieval

On thirty sealed questions, scored once by the release binary, median of three
runs, with 0.22.0 measured on the same corpus, the same instrument and the same
split:

| | 0.22.0 | 0.23.0 |
|---|---|---|
| hit@1 | 22/30 (73 %) | **22/30 (73 %)** |
| hit@3 | 24/30 (80 %) | **24/30 (80 %)** |
| hit@8 | 27/30 (90 %) | **25/30 (83 %)** |
| identifiers in the top three | | **12 of 12** |
| wrong-yes on `path` | 0 | **0** |

Spread was zero on every figure of every configuration measured.

**hit@8 is two questions worse than 0.22.0, and this release knows exactly
why.**

The cause is full-precision rescoring, which 0.22.0 named as unbuildable because
the store kept only 4-bit codes. Stores now write an `exact.f32` sidecar beside
the codes and the query path reads back only the candidates it is about to
reorder — and reordering them by exact cosine costs recall at k=8. Reciprocal-
rank fusion weighs a candidate by its rank, so a chunk the codes placed third can
fall far enough under the true vectors to lose its contribution and leave the top
eight. The pass ships because it is the groundwork the next release needs, and
the number it costs is stated here rather than buried.

It was found by elimination, not guessed at, and four candidates were ruled out
by measurement first: the fastembed bump this release carries (0.22.0 scores 27
with fastembed 6.1.0 too), the constants extraction, the candidate-pool depth,
and a graph-seed interaction that was real, was fixed, and turned out not to be
the cause. The corpus indexes to 4 267 chunks in every one of those runs, so
chunking was never it.

Constants are extracted as symbols in twenty more languages, not Rust alone.

The sealed split is redrawn from the same 107 questions with a new recorded
seed, because the thirty drawn for 0.22.0 stopped being held out when eight
questions' spans were completed after that set had been scored. It is weaker
evidence than that one was — the work has now seen all 107 — and `split.yaml`
says so rather than leaving it to be noticed.

### Fixed

- Warm query p50 and peak indexing memory are measured again. The stage that
  produces them returned early unless `OLD` named a 0.6.0 binary, so 0.22.0
  recorded both as NOT MEASURED while the suite still exited 0. Against 0.21.0
  on identical corpora: **6.5 / 13.7 / 129.9 ms** at 700 / 7 000 / 70 000 chunks,
  against 5.2 / 12.4 / 130.4 ms. Opening a store is now flat with corpus size —
  150 MB at 700 chunks and 149 MB at 70 000, where 0.21.0 paid 215 MB for a
  small one.
- `#104` closes. The GitHub-hosted macOS runner reports an Aqua session and a gui
  domain and still will not keep a user agent alive; two probes were written for
  it and both were disproved, so the host is named in the harness's own output
  and the known-failures row is gone. A row there turns a check that cannot run
  into one that ran and failed as expected, which is how a skipped check comes to
  read as a passing run.
- The native smoke harness runs only on release pull requests. Three runners and
  eight minutes per dependabot bump bought nothing: the installer and the shipped
  artifact do not change because a transitive crate did.
- sha2 0.11 finalises to a value that no longer implements `LowerHex`. One place
  now produces every SHA-256 hex string semlith emits, and a test pins the
  published vectors, so the bump is proven to move no digest and therefore no
  store's content hashes.

### Changed

- `tools/list` is thirteen tools at 4 441 bytes, about 1 111 tokens, against
  twelve at 3 995 and 999. Both ceilings are restated at the measured figure
  rather than at a round number chosen to fit it.
- `semlith stats` says whether a store carries the rescoring sidecar and how many
  definitions it has retired. A store without either answers slightly worse and
  slightly less, and neither was visible from the answers themselves.

## [0.22.0] - 2026-09-19

Retrieval was measured by an instrument that could not measure it. This release
rebuilt the instrument first and only then moved the number, which is why the
figures below are lower than the ones they replace and mean more.

On thirty questions held out before any ranking work, scored once at the end:
hit@1 **66 %**, hit@3 **76 %**, hit@8 **83 %**, against 0.21.0's 60 / 73 / 83 on
the same corpus through the same harness. On the seventy-seven the work was
tuned against: 71 / 81 / 87 against 62 / 72 / 84 — and the distance between those
two gains is what tuning against a visible set is worth.

**The gate this release was specified against is not met.** It asked for hit@8
at 95 %, hit@3 at 85 % and hit@1 at 70 %. The gate moves to the next release
rather than being restated as met, and what stands in its way is named on the
performance page.

**Every retrieval number this project published before today was wrong**, and in
the same direction. They were taken over a corpus that moved with every commit;
against a question set in which 47 of 92 spans no longer held the symbol they
named; and by a harness in which a `path` question counted in the denominator
and could never record a hit, which capped hit@8 at 87 % by construction. They
are withdrawn rather than updated.

### The measuring stick, before the ranking work

- **The retrieval harness indexes a pinned corpus, not the working tree.**
  `tests/fixtures/retrieval/corpus` is the 0.21.0 tree at `4e8df39`, less
  `tests/drive` and less the retrieval fixtures themselves — 146 files and
  3.1 MB, recorded in `corpus.yaml` and asserted by file count and byte total
  on every run. Until now the harness copied `src`, `tests`, `docs` and
  `AGENTS.md` out of whatever tree it was compiled in, so every figure it
  printed moved with the repository as well as with the ranking. That is why
  the README said 12/18/26 of 47 on the same day the harness said 10/14/19.
- **The question set is 107 questions, split 77 development / 30 sealed.** The
  57 written for 0.14.0 are re-pinned to the snapshot — 47 of their 92 spans no
  longer held the symbol they named — and 50 new ones were written from reading
  the snapshot, reaching into the files the old set never touched. The split is
  seeded and stratified by shape and tool, and the sealed thirty are scored once
  at completion, behind `SEMLITH_RETRIEVAL_SEALED`; the harness prints which set
  it is scoring on its first line.
- **Every figure is the median of three runs, with the spread beside it,** and a
  run is an index and a scoring rather than a second scoring of one store. The
  drift issue #88 records was at index time, so three scorings of one store are
  one run reported three times. `symbol` and `neighbors` questions are scored
  rather than skipped.
- **A `path` question can be a hit.** It was counted in the denominator and could
  never record one, so every path question was a permanent miss however well the
  tool answered it — one run reported "chains found 6 of 7" and "wrong yes 0"
  beside ten path questions missing at k=8. Ten of seventy-seven questions unable
  to score capped hit@8 at 87 %, which is below the gate this release ships
  against, so the gate was unreachable by construction rather than by retrieval.
  Every retrieval figure this project has published understates itself for this
  reason.

### Retrieval

- **An identifier-shaped query puts the definition first.** Typing a name you
  already know returns the chunks that define that name above the fused order,
  badged `definition`. Reciprocal-rank fusion is nearly flat across the first
  ranks, so one authoritative list placing a definition first was outvoted by
  two vague lists placing something else fourth and fifth — and five identifier
  questions on the pinned corpus had no satisfying span in the first eight
  results, two of them definitions that ranked first in the keyword index alone.

### Fixed

- **The native smoke harness no longer writes under your own home** (#106). It
  pinned `SEMLITH_HOME` and not `HOME`, and a client configuration lives under
  the user's home, so a run on a developer's machine rewrote that developer's
  real Claude Code, Cursor and Codex registrations. It now redirects `HOME` too,
  and a new check compares every client configuration path in `docs/clients.md`
  by checksum before and after the run.
- **The smoke harness says what supervision it found** before deciding whether
  a login service can be tested — `launchctl managername` on macOS,
  `systemctl --user show-environment` on Linux — so a log says why a check was
  skipped rather than only that it was.

  **#104 is not fixed**, and the attempt is recorded rather than buried. The
  aim was to tell a host that cannot supervise from one that can, so
  `cli/service/recovers` could skip instead of being carried as an expected
  failure. Two probes were tried on real runners and both were wrong: the GitHub
  macOS runner answers `launchctl print gui/<uid>` and reports an `Aqua` session,
  and still will not bring a killed user agent back. It presents every property
  a real login session has. The known-failures row is back, now carrying that
  finding, and #104 stays open.

## [0.21.0] - 2026-09-18

On 2026-09-17 a session opened with no semlith server. The registration was
correct, at user scope, and the installed binary answered `initialize` in well
under a second over six stores. It happened again on 2026-09-18. Nothing
anywhere said why.

The cause was found before a line of this release was written: `~/.claude.json`
held `projects["…/live/semlith"].disabledMcpjsonServers` containing `semlith`.
The server was registered and switched off for one directory. `claude mcp list`
run from anywhere else reported it connected, so every check short of asking
from the affected directory passed.

This release is about that class of failure — semlith absent, with nothing
saying so — from every side it can be reached.

### semlith is there before a client asks

- `semlith start --service` installs the daemon as a login service: a launchd
  user agent on macOS, a systemd user unit on Linux, a logon task on Windows.
  It runs from the next login onwards, and on macOS and Linux a daemon that
  exits is restarted within seconds with nobody present. `semlith start
  --no-service` removes it and leaves a running daemon and every store exactly
  as they are.
- `semlith setup` and the installers install it, including where nothing can
  answer a prompt — a piped installer, CI, `--yes`. A user who never reads the
  prompt is the user a login service is for. `--no-service` opts out, and so
  does `SEMLITH_NO_SERVICE=1`, which both install scripts and `semlith setup`
  itself read — so a provisioning script gets the same answer whichever of them
  it reaches for. **Installing semlith now starts a daemon**, so anything that
  wants to run its own should opt out; that is what the harness does.
- Installing onto a port something already holds registers the service for the
  next login and leaves the running daemon alone. Starting a second one would
  lose the bind and exit, and `KeepAlive` would start it again.
- On macOS, a binary inside `~/Documents`, `~/Desktop`, `~/Downloads` or iCloud
  Drive is refused rather than installed. A launchd agent pointing at one
  installs cleanly, reports a live pid, and then stops inside the dynamic
  linker before it can write a word to its own log: no error, no timeout, no
  port. The refusal names the directory and where to install instead.

### The handshake no longer waits for the embedding model

- `semlith mcp` answers `initialize` and `tools/list` before any model is
  loaded. It used to load every distinct model first, so a client's startup
  timeout could expire on an ONNX session or a model download and report no
  server at all. The model now loads on a background thread; only a tool call
  that needs it waits. The tool list is byte-identical to 0.20.2's.
- A machine with nothing indexed gets a server instead of an exit code. A fresh
  install wired into a client used to end the process with "no semlith store
  covers …" before writing a byte of protocol. The tools are listed, and the
  first call that needs a corpus carries the message that used to be fatal.
- `semlith mcp` no longer claims a privacy rejection for a file that is not
  there. Every start printed one line per store — six on the machine this was
  found on — saying `daemon.json` "is not a file this user wrote privately",
  naming paths that answer `No such file or directory`. Those lines were the
  first thing in a client's log for anyone debugging an absent server.

### `semlith doctor` names the step that failed

- A server registered at user scope and switched off for one directory is
  reported as a fault in that directory, naming the file, the key and the
  directory, with the command that turns it back on. It is never re-enabled
  without being asked: switching a server off is a choice, and naming it is
  semlith's job. From any other directory the row is green and still says which
  directory it is off in.
- Every registration semlith writes names the resolved absolute path of the
  binary rather than the bare command `semlith`. A bare command launches only
  from a PATH that happens to carry the binary, and the PATH a login shell
  builds is not the one a service manager hands a job.

### Housekeeping

- The native smoke harness on all three platforms installs the login service,
  kills the daemon and confirms it comes back, and checks that the handshake
  answers with the embedding model made impossible to load.

## [0.20.2] - 2026-09-18

A full manual drive of every portal page on 2026-09-17 — every button, filter,
picker, toggle, sort, index run, search, graph interaction, agent action,
privacy scan and about row, at desktop, tablet and phone widths — found 62
defects. This release fixes all of them, and adds the scripted browser drive
that replays every one of their reproductions as a standing gate.

### The product no longer contradicts itself

- A store holds only what its roots cover. The index boundary treated the whole
  home directory as inside every store's boundary, so any store on the machine
  could swallow any other's corpus and be allowed — the `semlith` store held 262
  files belonging to another store, every search across all stores returned them
  twice, and the store label on the duplicate was wrong. The home directory is
  now the fallback only for a store with no registered roots. A store reconciles
  what it should not hold when the daemon opens it, logging the count and showing
  it on the Stores page, and `semlith index` does the same — with
  `--reconcile report` to see the count before anything is dropped. The files on
  disk are untouched.
- One search is one retrieval. A search wrote a ledger row into every open
  store, so every figure on the Retrieval ledger page scaled with how many
  stores happened to be open: sixty-three queries recorded for about a dozen
  searches. The rows stay per store — that is what keeps each store's hash chain
  its own and each row's token counts about its own hits — and they now share a
  query id, which is what "queries recorded" counts. Rows written before this
  version have no id and are each their own retrieval, as they were; the chain
  is not rewritten, and the page says so.
- `LAST WRITE` is the store's last write, read from the store rather than from
  this daemon's memory of its own session. A store with 438 files in it no
  longer reads `never`.
- `semlith ledger` and the portal both print local time with the zone offset,
  from the operating system rather than from UTC arithmetic. One dataset, one
  clock.

### Index runs tell the truth about what they did

- Runs are keyed by run id rather than by store. A second run against the same
  store used to write its header over the first one's card while the body kept
  the previous run's log.
- A finished run offers **Remove** and not **Stop**. Stop on a finished run
  opened a confirm promising to undo everything it had embedded, did nothing
  visible, and left the store carrying a cancellation that killed its next run
  at 0% — with the file fetched, written to disk and never indexed, and no error
  anywhere. A late stop is refused, and the cancellation is cleared when a run
  is admitted.
- Live runs sort above finished ones, a finished card folds to one line, all the
  finished cards can be cleared at once, and the "N runs queued." line clears
  when nothing is queued.
- The live chunk counter is the run's, not the slice's. It climbed to a flush
  boundary and fell back to single figures, which reads as a run losing work.
- A store the portal creates holds its watcher off until the run that is about
  to index it arrives, so a run no longer finds its own files unchanged and
  reports `1 indexed … 1 chunks` for a store that has just gained three files.
- A run that is rewriting its shards says so. Every two hundred files it flushes
  and rewrites, which on a large corpus is twenty seconds with the bar not
  moving and nothing said.

### Features that did not work

- **Adopt existing .semlith** adopts. It takes the folder that holds the store
  as readily as the store itself, the picker lists `.semlith` directories and
  marks a folder that holds one, and a failed adopt leaves the picker where it
  failed rather than closing it and losing every step of navigation.
- **Add from a URL** has its own target-store selector. The control it actually
  read was a dropdown in a different panel, so every URL — valid, private or
  nonsense — was refused with the same store-selection error, and the private
  address refusal was unreachable from the portal.
- **Open in Files** opens Files filtered to that store. The Files page has a
  store control of its own, and all seven of its columns sort, so there is a way
  in the portal to look at one store's files.
- **Projects under a folder…** has Up and drill-down, the same navigation the
  folder picker beside it has always had, so it can be pointed at a monorepo
  anywhere on the machine.
- The graph's edge-kind filters filter. With all six off it drew every edge and
  the summary asserted a number that did not describe the canvas. The edge count
  is the count of edges drawn, and an edge two stores both know is drawn once —
  a twenty-node subgraph reported more edges than the whole graph.
- Changing `lang:`, `path:` or the token budget re-runs the search, like every
  other control on the page.
- The Retrieval ledger page shows the ledger: the rows `semlith ledger` prints,
  paged and sortable.

### The HTTP surface

- An unknown path answers `404`, with `401` kept for a request that failed the
  token. A wrong path in the PWA manifest read as an authentication failure and
  sent whoever debugged it to look at the token.
- `site.webmanifest`'s icon paths resolve, so a page load logs no console error.
- `/api/files?limit=` above the maximum answers `400` naming it, the same
  contract `offset` already had, rather than clamping silently.

### Copy, states and polish

- A registry entry whose directory is missing is shown as missing, naming the
  path that is absent, and is offered nowhere a real store is offered.
- The Machine limits panel's derivations are computed from the numbers it
  prints: a negative headroom says the floor applies, MB and MiB are one unit,
  "threads each" recomputes when "runs at once" changes, and a saved value is
  called saved rather than derived.
- Doctor gives a fix command only for a client that is on this machine, and
  where two commands are genuinely right for one state the cell says why.
- The Claude Code HTTP stanza carries the `--scope user` the paragraph above it
  insists on; inline code on the Agents page renders as code; closing the MCP
  endpoint asks first; and the dry run is the primary button while the one that
  writes ten configuration files is the secondary.
- Four model notes described a different model than the row they sat on, the
  model semlith actually runs showed no size, and sorting by size buried the
  only rows that had one.
- The Privacy page's Rules badge says it is about new writes, and the scan below
  it says it is about what is already stored.
- The theme control offers system, light and dark, so following the operating
  system is reachable again.
- Truncated paths carry a `title`, four tables carry captions, unselectable rows
  in a picker are dimmed, pickers sort case-insensitively, the code preview fades
  where a line continues, the tablet stat tiles break three and two, a phone's
  store chips are one scrolling row, and a sub-second run reads in tenths.
- The first search after the daemon starts says it is loading the embedding
  model rather than showing five seconds of "searching".

### The gate

- `tests/drive/` drives Chrome over the DevTools Protocol and replays the
  reproduction for every one of the 62 findings, asserting the corrected
  behaviour and writing a transcript and a screenshot per check. It runs in the
  native smoke harness on Linux, macOS and Windows.

### Unchanged

- The MCP tool list, the tool schemas and the store format. Agents see the same
  twelve tools with the same contracts, and a 0.20.1 store opens without
  migration.

## [0.20.1] - 2026-09-17

### Fixed

- `install.ps1` can replace a semlith that is already installed. It moved the
  unpacked binary into place with a single `Move-Item -Force`, and Windows will
  not write a file over an executable that is already there — so every
  re-install ended at "Cannot create a file when that file already exists"
  while every first install worked. It now renames the installed binary out of
  the way before moving the new one in, and puts it back if that fails, which
  is the sequence `semlith upgrade` has always used. The installer is served
  from `main`, so this reaches everyone without a release.

## [0.20.0] - 2026-09-17

### A sliced run carries on instead of starting over

- A run yields the writer back to the watcher every 45 seconds and returns as a
  fresh job. That job carried the run's *roots*, so each slice walked the tree
  from the top and re-opened and re-hashed every file the run had already done,
  to be told each time that it was unchanged. It was correct — indexing is keyed
  on content hashes — and it read as a run restarting every 45 seconds, and it
  made a run of N files over S slices read N x S files instead of N. A slice now
  carries the remainder of its own walk, and the orphan sweep happens on the
  slice that reaches the end rather than on every one of them.
- The progress a page shows belongs to the run rather than to the slice, so the
  counter no longer returns to 1 partway through.

### The run clock

- Starts when the run is submitted, not when the writer reaches it: the wait for
  a writer is time you are waiting.
- Spans every slice. It used to be measured inside the one function a slice
  runs, so it restarted from zero each time.
- Stops while a run is held, and freezes at its total when the run ends.

### The Doctor page

- Has a navigation icon. It was the one item in the rail that rendered nothing.
- Its Clients and Rules sections use the same layout as every other section in
  the portal. They were bare cards with no padding, so the title sat against the
  border and the table squared off the corner beneath it.

### A run lives in the daemon, not in the page that started it

- An index run is the daemon's: its id, paths, status, counters, clock, the last
  500 lines of its log and its closing summary. Leaving the Index page,
  refreshing it or closing the tab changes nothing, and coming back shows every
  run where it is with its log carrying on from the last line that tab saw. Until
  now the run *was* the streaming response the page held open, so the tab that
  pressed the button was the only thing that knew the run was happening. The work
  carried on — the work is the store's — but nothing on screen could find it
  again. A run is cut short by its own Stop or by `semlith start` ending, and by
  nothing else.
- The snapshot is written by the same `say` closure that emits every event, so
  the card and the log cannot disagree about what happened.
- The Index page draws one card per store, each with its own Pause, its own Stop
  and its own log, read by a cursor so two tabs open on the same run each see
  every line exactly once.
- **`POST /api/index` no longer streams.** It answers immediately with the run
  ids and store names. A script reading its NDJSON is the one thing this release
  breaks; poll `GET /api/index/runs` instead. The stream stays for a forwarded
  `semlith_index`, whose caller blocks on the answer and never held an HTTP
  worker. `POST /api/add` answers the same way, and its fetch is still
  synchronous because its refusals are what the caller has to be told.
- The elapsed clock was measured around one slice. A run hands the writer back to
  the watcher every 45 seconds and returns as a fresh job, so the reading
  restarted from zero every 45 seconds and the page faithfully redrew a run that
  had just begun. The clock belongs to the run now: it starts at submission,
  spans every slice, stops while the run is held, and freezes at its total.

### One folder becomes one store

- `POST /api/index` takes `"store": "each"` — one store per path, each resolved
  through the same function `semlith index <path>` resolves through, suffix and
  all, so indexing a folder from the page and again from a terminal produces one
  store rather than two. No store named means `each` for several paths and what
  it always did for one: three folders are three corpora, and putting them in one
  store is a choice nobody made.
- `semlith index --each` is the same choice in the terminal, sequential — one
  process, one embedder, one store at a time. Somebody who wants them in parallel
  runs the daemon, which is what it is for. `--each` with `--name` is refused,
  because a name is a name for one store.
- `semlith index --projects <FOLDER>` takes the paths from the git repositories
  directly under that folder and implies `--each`. A `.git` file counts as much
  as a `.git` directory, so a worktree and a submodule are on the list; where
  none of the children is a repository its plain subfolders are used instead. One
  level only: a monorepo is one store, and its nested repositories are its own
  business.
- The Index page has the same list as a checklist, from `GET /api/projects` and
  the same discovery function, so the page and the terminal cannot disagree about
  what is under a folder. A repository an existing store already covers is shown
  unticked rather than hidden — "nothing here" and "all of it is done" are
  different answers.

### Runs wait for each other, and the daemon decides how many

- Each store's writer used to take the next job on its own queue with nothing
  above it, so eleven open stores meant eleven runs at once whatever the machine
  had. A run is admitted only while fewer than runs-at-once are running and
  otherwise waits in one queue ordered by submission, with its position on its
  card and in the snapshot. The head is admitted the moment a run finishes, stops
  or fails, with the page open or not. The watcher's own re-embeds bypass
  admission: holding a file save behind eleven queued repositories would make the
  watcher useless exactly when the machine is busy.
- `POST /api/index/control` gains `dequeue`, and a queued card's button reads
  **Remove**. It answers at once and confirms nothing, because nothing of it was
  embedded — which is the whole difference from stopping a run that is going.
- A new `src/system.rs` reads logical cores, physical cores where the platform
  says, total memory and memory free now — `/proc/meminfo`, `sysctl` and
  `host_statistics64`, `GlobalMemoryStatusEx` — with no new dependency. From that
  it derives runs at once (memory free less a 2 GiB reserve over a per-run peak,
  capped by the cores with one kept free so the portal still answers, floor 1),
  threads per writer (the embedder's threads split between the runs and held
  inside the cores) and index memory per store (512 MiB, doubled past 16 GiB of
  headroom and again past 64 GiB). Each carries the one-line reason it chose what
  it chose, and the portal prints that reason beside the field.
- The three are settings rather than constants: `SEMLITH_INDEX_PARALLEL` (new),
  `SEMLITH_EMBED_THREADS` and `SEMLITH_INDEX_MEMORY` win, then
  `~/.semlith/settings.json`, then the derivation. An explicit variable is an
  instruction from whoever started the process, so the page cannot overrule one
  and says so on a field it cannot change. The file is written the first time a
  field is moved and never before. `semlith start` prints all three with their
  source.
- Changing runs-at-once takes effect on the next admission: raising it admits the
  head immediately, lowering it stops nothing already going, because a run holds
  a writer and undoing it would cost the work it has done.
- A daemon that ends with runs queued drops them, and its next start names each
  on that store's event feed as never started — along with any run that was going
  and what it had committed. A folder that never started otherwise leaves no
  trace anywhere, and the way anybody finds out is noticing the search results
  are thin.

### The portal reads live

- `GET /api/changes` returns six monotonic integers, one per data domain, each
  bumped in the one function that writes that domain. Every page polls it once a
  second and refetches only the domains that moved, so a quiet daemon with a tab
  open costs one small request a second. The Stores rows and their event feed,
  the Index cards, the Agents clients and their query counts, Ledger rows as they
  land, Privacy rules after a fix and a run count in the navigation on every page
  all read from that one clock. A tab in the background stops asking and catches
  up in one pass when it comes back.
- It is a poll and not a server-sent stream because a stream holds one of the
  daemon's eight HTTP workers for as long as the tab is open, which is the same
  constraint the run-state work above exists to respect.
- Search, Read and Graph are not refetched on a timer. Each is the answer to a
  question somebody asked, and redrawing it under them would be answering a
  different one.

### Also

- The Doctor page has a navigation icon and the card padding every other page
  uses. It was the one rail item with nothing to identify it, and its two
  sections had titles sitting against the border.

## [0.19.0] - 2026-09-17

### One unreadable file no longer ends the run

- A file that fails on its own content — a truncated PNG, a source file
  tree-sitter cannot parse — is reported `failed` with the decoder's or the
  parser's own message, and the run indexes the next file. Until now the first
  such file ended a run over ten thousand of them, which is what an index of a
  real Windows project tree kept doing. A failure of the embedding batch itself
  is the model failing rather than a file, and is still fatal.
- Every skipped file says why, from a closed set: `empty`, `over 8 MiB`, `not a
  regular file`, `unreadable` with the operating system's own words, `binary`,
  `no text in this document`, `not a decodable image`. An Angular tree's
  generated `.component.scss` files and a Python package's `__init__.py` files
  read as `empty` rather than as two thousand files that quietly went missing.
- The `done` event, the CLI's last lines and `semlith_index`'s return count the
  skipped by reason and name every failed path. `semlith_index` returns a
  summary rather than a tool error: a run that skipped one corrupt image and
  indexed nine thousand files succeeded.
- A file whose reader produced nothing used to be counted and never reported, so
  the portal's progress bar stopped short of its own total on any tree with
  binaries in it. Every file the walk yields now produces exactly one event.
- Entries the walk itself cannot read are `failed` files on the same channel
  rather than a line on stderr the daemon never sees.
- The watcher survives a per-file failure. A save that failed to embed used to
  stop the watcher thread for that store, so every later save in that tree was
  silently never indexed; it is now a line on the store's feed and `watching`
  stays true.

### Credentials

- A content scan runs on every file's text before it is chunked, stored or
  embedded, including the text a reader produced from a `.docx` or a notebook.
  It knows fourteen credential shapes whose prefix is the issuer's own
  declaration of what the string is, plus one generic rule: a key-like name
  assigned at least twenty characters of high-entropy text. A match refuses the
  whole file and names the kind and the line — never any character of what it
  matched. `--include-secrets` indexes it anyway, and says how many it took in.
- The deny-list widened to every environment-variable file rather than `.env`
  and `.env.*` alone, and to the per-user credential files the hidden-file rule
  used to catch on its own: `.npmrc`, `.netrc`, `.pypirc`, `.pgpass`,
  `.htpasswd`, `.boto`, `.s3cfg` and `*.ppk`. `.env.example` is refused on
  purpose: the name says what the file holds, whatever today's contents are.
- A refused file that an earlier run indexed is evicted in the same pass, and
  the refusal says so. A store does not keep holding what semlith has decided it
  will not hold, so a `dev.env` that 0.18.0 indexed leaves on the first run
  under this release.
- `semlith scan [STORE]` runs both rules over everything a store already holds,
  prints each file semlith would refuse today, and exits non-zero while any
  remain. `--forget` evicts them. The portal's Privacy page has the same list,
  from the same function, with a Forget beside each row. There is no MCP tool
  for it: an agent is not the party that decides what a store may hold.

### A whitelisted dotfile is indexed rather than refused

- The hidden-file rule now applies only to a path the caller named. A `.gitkeep`
  the walk yielded because the user's own `.gitignore` asked for it — `dist/*`
  then `!dist/.gitkeep` — was being walked and then refused for being hidden,
  which is the walk contradicting itself. `semlith index ~/.npmrc` is still
  refused, and the credential rules still apply to both.
- **This changes what a store holds on a re-index.** A tree whose `.gitignore`
  whitelists dotfiles will gain them. The widened deny-list above is what keeps
  that from meaning a credential.

### Fixed

- `semlith index` from a second process while `semlith start` is running
  produced a store the portal and every agent could not see until the daemon was
  restarted. The daemon now re-reads the registry on every Stores read and on
  every by-name miss, and opens what it finds. A directory another process holds
  the lock on is listed as being written and tried again on the next read; one
  that is no longer there is listed as missing.
- `semlith_symbol` and `semlith_path` returned Windows verbatim paths —
  `\\?\C:\work\api\src\lock.rs` — which no editor opens and no shell
  completes. They, and the daemon's own file events, render like every other
  surface now. The store still keeps the verbatim form as its key.
- The home directory was canonicalised twice per file to answer a question that
  cannot change during a run, which on Windows is two opened handles per file.
  Once per run now.

### Also

- `semlith_pattern`, `semlith pattern` and `/api/pattern` take `path` — the same
  glob filter every other surface takes, which this one ignored — and `offset`,
  so a listing the 200-match cap cut short can be continued. The truncation line
  names the offset that continues it.
- The portal's Index page shows the elapsed time, corrected to the daemon's own
  clock on every file so a backgrounded tab cannot drift, counting through a
  pause and frozen on the total when the run ends.

## [0.18.0] - 2026-09-16

### Every agent client on the machine, from every project

- `semlith setup` registers semlith in every client that documents a
  registration command, at the scope that client spells "every project", rather
  than registering Claude Code alone and printing the other twenty-six as
  stanzas to paste. `--yes` registers too, where it used to skip the step.
- Every registration is the stdio form: the client launches `semlith mcp`, which
  reads the agent key from `~/.semlith/agent.key` itself. No configuration file
  semlith writes carries the key or names `${SEMLITH_AGENT_KEY}`, and a rotation
  reconfigures nothing.
- An existing semlith entry is removed before the new one is added, at every
  scope the client has — including the project-scope entry in `~/.claude.json`
  that made semlith invisible from every directory but one.
- `semlith setup --register-all`, and a control on the portal's Agents page,
  write the configuration file of the ten clients that have no registration
  command. Every path is listed before anything is written, each file is backed
  up beside itself, each merge keeps every key it did not come to change, and a
  file that does not parse is refused rather than replaced.
- `docs/clients.md` carries the registration facts in its fence info strings, so
  the document a human reads and the one `src/clients.rs` parses are one file.
- The shell startup block `semlith setup` writes carries `PATH` and nothing else.
  It used to export `SEMLITH_AGENT_KEY` by reading the key file at every shell
  start, which made sense while every client stanza named that variable; none
  does now, so the export put a credential into the environment of every process
  you start in exchange for nothing. A block written by an earlier version is
  replaced — `semlith setup` used to leave any block it found alone, so an
  upgrade kept the export for ever.

### `semlith doctor`

- New command, with `--json` and `--fix`. Per client: installed, registered, at
  what scope, and what to run otherwise. Plus the four Privacy rules that are
  readings of this machine. Exits non-zero when something is wrong.
- A portal view of the same report, from the same route.

### The Privacy page can fix what it reports

- Every failing rule carries the command that repairs it, copyable.
- `directory modes`, `agent key`, and `model cache` when the cache is your own
  carry a button as well. A repair narrows access, is idempotent, touches only a
  path semlith owns, and is confirmed by re-running the rule's own check; it
  reports `0700, was 0755` so it can be undone by hand.
- `private addresses` gets the manual step and no button. It fails on a variable
  in the environment the daemon inherited, and no process can unset a variable in
  its parent's.
- Fixed: the `agent key` check rendered the same sentence whether the mode was
  compliant or not, so a key at 0644 read exactly like one at 0600.

### Fixed

- One corpus indexed twice now produces one index, and the retrieval harness
  reproduces its own numbers (#88). Three runs of one binary over one corpus
  gave three different hit@k, the graph-only denominator moved, and bytes per
  answer tracked where the corpus was checked out. Four causes, all measured:
  the graph walk read its frontier out of a randomly-seeded `HashMap`; the file
  walk took whatever order the filesystem gave it, so chunk ids moved; the
  fusion and rerank sorts left exact ties where they found them; and the index
  checkpoint was timed rather than counted, so it split an embedding batch at a
  different point on every run — and the embedder pads a batch to its longest
  sequence, which changes the last bits of every vector in it. The maps are
  ordered, the walk is sorted, both sorts are total, and the checkpoint interval
  counts files.
- `SEMLITH_CHECKPOINT_SECS` is now `SEMLITH_CHECKPOINT_FILES`. It was never part
  of the documented environment — it exists so a test need not wait thirty
  seconds — and it is what made an index run depend on the clock.

## [0.17.3] - 2026-09-16

### Credit where the index comes from

Semlith's vector index is [turbovec](https://github.com/RyanCodrai/turbovec), by
Ryan Codrai, under the MIT licence, and it implements TurboQuant — ["TurboQuant:
Online Vector Quantization with Near-optimal Distortion
Rate"](https://arxiv.org/abs/2504.19874), Amir Zandieh, Majid Daliri, Majid
Hadian and Vahab Mirrokni. That is not an implementation detail: a
data-oblivious quantizer needs no training pass over the corpus, which is why a
store can be built from a file save with no rebuild as it grows. The README
named turbovec twice as a filename component, linked it nowhere, and did not
name the paper at all.

### Added

- A `## Prior art` section in the README, citing the paper by title, its four
  authors and its arXiv id, and turbovec by author, licence and repository, with
  two sentences on what data-oblivious buys a local index. The first prose
  mention is a link as well.
- `tests/readme.rs` asserts the README carries both the turbovec repository URL
  and `2504.19874`, so an edit that drops either fails the build. Its line
  ceiling moves from 500 to 520 for the new section, once, with the reason in
  the doc comment beside it.
- `tests/portal.rs` asserts no semver literal appears in a user-visible string
  in `src/portal/app.js`. This is the README's release-content gate applied to
  the surface a user reads inside the product, which had none.

### Fixed

- `NOTICE` named BAAI/bge-small-en-v1.5 as the default model, which the product
  stopped using. It names granite-embedding-small-english-r2 at int8 and the
  repository it is fetched from, the CLIP ViT-B/32 vision and text pair a store
  fetches once it holds an image, and the licence each one states. Its turbovec
  block cites the paper rather than gesturing at "Google Research", and ONNX
  Runtime and hf-hub are named with what each one actually downloads.
- `docs/architecture.md`, which the README calls the full account, described the
  single-file index that store format 2 replaced in 0.7.0 — including a
  crash-safety argument and an atomic-write argument stated over the wrong
  object. Every such passage is re-derived from the code that writes a shard:
  the rename gives per-shard atomicity and nothing more, and what covers an
  interrupted run is the hashes being committed last. The store diagram is now
  the directory as it is on disk.
- The portal's About page said forty grammars arrived in a named release and
  that the binary had grown by a measured number of MiB against another one —
  three versions and four figures, hardcoded, where no reader could tell which
  build they described. The passage is gone and what a reader can act on is a
  clause in the paragraph above it.

### A Ctrl-C guarantee that CI can see fail

`an_interrupted_watcher_leaves_the_store_whole` had been failing since 0.17.0
and nobody heard, because it is `#[ignore]`d and CI does not run the ignored
set (#85). The cause was the test, not the product: it gave the spawned watcher
a hard-coded two seconds to install its signal handler, and the first exec of a
freshly linked binary spends seconds inside `execve` at zero CPU while the
kernel validates the Mach-O. The forty grammars 0.17.0 added took the binary
past the point where that finished in under two seconds, so the SIGINT arrived
before `main` did. `src/watch.rs` was never wrong.

- The test now waits for the watcher's own `watching …` banner, which is
  printed after the handler is installed, instead of for a clock. No number can
  be the right number there — the binary will grow again.
- `.github/smoke.sh` gains `cli/watch/sigint-whole`, which interrupts a real
  watcher and then checks the exit status, that no half-written index was left
  behind, and that every chunk still has a vector. It runs against the
  installed binary on `ubuntu-latest` and `macos-latest` on every develop PR,
  so the guarantee now has a gate that runs. Windows has no row by design:
  `watch::stop_on_signal` is `#[cfg(unix)]` and Ctrl-C there is a documented
  no-op.

### Removed

- The About page's `MCP revisions` row. Four protocol dates are a wire contract
  between the server and an agent client, not something a person reading About
  can act on. `GET /api/about` still returns them and dropping one is still a
  declared break.

## [0.17.2] - 2026-09-16

### Documentation describes the product that exists

An audit of the README against the shipped code found it describing a security
model removed in 0.14.0, warning readers off four Linux distributions that have
worked since 0.14.0, contradicting itself about graph coverage in two places,
omitting two of the twelve agent tools, documenting a portal page deleted in
0.16.0, and quoting a binary size two and a half times smaller than the one that
ships. Every one of those is corrected, and the numbers the README states are
now asserted against the code that defines them by `tests/readme.rs`.

### Added

- `docs/portal.md`, the first documentation of the portal: one section per page,
  how the daemon starts, and the concepts behind the graph, the search list and
  the two credentials.
- `docs/clients.md`, holding the client configuration stanzas moved out of the
  README. `src/clients.rs` and `tests/clients.rs` read them from there now.
- `docs/performance.md`, holding the benchmark tables with their reproduction
  commands and the release each was measured for.
- `tests/readme.rs`, which parses the counts out of the README and asserts each
  against its source — languages, edge kinds, tools, commands, formats, image
  types and clients.

### Fixed

- The portal's Graph page drew four of the six edge kinds the store holds:
  `contains` and `aliases` were fetched from `/api/graph` and dropped before
  painting, while the hover card counted them anyway. Both are drawn, both have
  a filter chip, and the caller and callee counts are taken over what is drawn.
- `src/graph.rs`'s module comment still said six languages carry edges, which
  0.17.0 made false.
- Four places said a rotated agent key stays valid until the daemon exits,
  including the message the portal prints after a rotation. It has been fifteen
  minutes since 0.14.0.
- `docs/compatibility.md`'s covered-surface table named none of `symbol`,
  `neighbors`, `path`, `ledger` or `drop`, which are stable commands.
- `CONTRIBUTING.md` said CI runs on Linux and macOS, and did not mention the
  `msrv` or `scripts` jobs.

## [0.17.1] - 2026-09-15

Ten bugs. Four of them are one bug: Windows sets no `HOME`, and semlith read it
in nine places that each had a different answer when it was missing. The rest are
what a person meets on the first day — a path printed in a form nothing opens, a
pipe closed early, a root that cannot be read, a forget that removes nothing, a
page parameter checked and ignored. No new command, no new tool, no new argument
and no schema change.

### One home-directory helper

- **#70 — the store home resolves on Windows.** `semlith::home::user_home()` is
  the only place in `src/` that reads the environment for a home directory:
  `HOME`, then `USERPROFILE`, then `HOMEDRIVE` plus `HOMEPATH`, and an error
  naming `SEMLITH_HOME` when it knows none of them. `stores_root`, `bin_dir`,
  `registry_path`, `agent_key_path`, `Registry::dir_of` and `model_cache_dir`
  return a `Result` and every caller propagates it. The Windows store home is
  `%USERPROFILE%\.semlith`, the directory `install.ps1` already puts the binary
  in.
- **#71 — the portal's directory browser refuses instead of rooting at the
  drive.** `GET /api/dirs` answered from the filesystem root when the home was
  unknown, and then refused the user's own profile as outside it. It answers 500
  and names the variables to set.
- **#72 — the directory deny-list fails closed.** A path that cannot be checked
  against `~/.ssh`, `~/.kube` and the rest is refused rather than waved through.
  On Windows, where the home never resolved, those rules had never run at all.
- **#73 — a run with no home is an error, not a store in the working
  directory.** `home()` and its silent `./.semlith` fallback are deleted. They
  were writing a store, a registry, an agent key and 52 MB of model weights
  wherever the process happened to start.

### Fixed

- **#74 — paths print in the form the platform opens.** `canonicalize` returns
  the verbatim form on Windows, so every locator began `\\?\` — which no editor
  opens and nobody pastes back. The prefix is stripped where a path becomes
  text — search hits, file rows, image rows, symbol rows, call-site paths — on
  the CLI and its `--json`, in MCP tool results and in the portal's
  `/api/search` and `/api/files`. The store keeps the verbatim form, which is
  what makes a path over 260 characters work, and `semlith read` accepts either.
- **#75 — `semlith files | head` exits quietly.** It printed a panic and exited
  non-zero. On unix the default `SIGPIPE` disposition is restored at the top of
  `main`; on Windows, which has no `SIGPIPE`, a hook turns that one panic — a
  failed print to a closed pipe, and nothing else — into a silent exit 0.
- **#76 — an unreadable index root creates nothing and registers nothing.**
  Opening a store is what creates it, so checking the paths afterwards left an
  empty store behind for a typo and exited 0. The roots are checked first, and
  the CLI, `POST /api/index` and `semlith_index` all refuse before a store is
  chosen. A run with a mix indexes the readable roots, names each unreadable one,
  records only the readable roots, and still exits 1.
- **#77 — `semlith forget` forgets the file the listing printed, and `semlith
  drop` runs at all.** `forget` resolved its store from the working directory
  rather than from the path it was handed, so a run from anywhere but the corpus
  removed nothing and exited 0; it is anchored on the path now, and a path no
  store holds is `nothing to forget: <path> is not indexed` on stderr with a
  non-zero status. `POST /api/forget` answers 404 for that case instead of 200
  with a zero count. `drop` panicked before deleting anything, because its
  positional argument shared the id `store` with the global `--store` flag, which
  clap refuses; the argument is called `name` and the usage line is unchanged.
- **#78 — `GET /api/search` applies the offset it validates.** It asks for
  offset + k hits and returns the page from offset, echoing `offset` back the way
  `/api/files` already does. The other read routes were audited in the same pass:
  every other parameter they validate is used.

### Notes

- **Five answers change where the old one reported success:** a blocked `index`
  run, a `forget` of a path that is not indexed, `POST /api/forget` on the same
  case, the rows `GET /api/search` returns for an `offset`, and the status a
  process ends with when the reader of its pipe goes away.
  `docs/compatibility.md` records each one with what it returned before.
- **A Windows user may have a stray `.semlith`.** Everything #73 wrote into the
  working directory is still there: look in whatever directory semlith was first
  run from, for a `.semlith` holding the stores, the registry and the model
  cache. This release stops creating it and does not move the one already there.
  A user who worked around #70 by setting `SEMLITH_HOME` is unaffected — it is
  still read first, and their stores do not move.
- **#82 — the harness ledger is empty of real rows.** Every entry in
  `.github/known-failures.txt` was a check one of these issues closes, so it goes
  back to holding only its header, and `portal-check.ps1` loses the
  `SEMLITH_HOME` fallback that stood in for the broken lookup.
- **No store format change.** `FORMAT_VERSION` stays 2, no table and no column is
  added, and a 0.17.0 store and a 0.17.1 store are byte-compatible in both
  directions.

## [0.17.0] - 2026-09-15

The code graph covered six of the forty-six languages `--lang` accepts. That gap
was a promise the product did not keep: `--lang kotlin` narrowed a search
perfectly well, and then `semlith symbol` answered nothing about the same corpus
with nothing saying why. It is closed.

### One language table

- **The extractor reads `filter::LANGUAGES`, the table the search filter reads.**
  `graph::LANGUAGES` — a second copy, six entries against forty-six — is gone,
  along with the extension table beside it. `graph::has_graph` answers whether a
  language carries symbols and edges by asking whether a grammar exists, and
  `graph::language_of` dispatches through the same `filter::language_of_path`
  the filter uses. A test enumerates the table and fails for a row that has
  neither a grammar nor an entry in `graph::WITHOUT_GRAMMAR` giving the reason,
  so the two halves cannot drift apart again.
- **Every language has a fixture that says what it must extract.** A grammar
  that compiles and extracts nothing would pass every other gate in the crate.
  `tests/fixtures/graph/<language>/` holds a real file per language and
  `graph::tests::FIXTURES` declares the symbols and edges each one must yield,
  with their kinds.

### Forty grammars

- **Twelve of the new grammars ship a tags query; twenty-eight do not.** Those
  get one under `queries/<language>/tags.scm`, written against that grammar's
  own node names in the same capture vocabulary, and nothing downstream can tell
  the two families apart.
- **Nothing is vendored and nothing is a git dependency.** Every grammar
  resolves from crates.io through `tree-sitter-language`, so `cargo publish` is
  unaffected. Two languages needed a crate other than the obvious one, because
  `tree-sitter` sets `links = "tree-sitter"` and a grammar depending on
  `tree-sitter` itself cannot coexist with the version this crate links: clojure
  uses `tree-sitter-clojure-orchard`, perl uses `ts-parser-perl`.
- **`THIRD-PARTY-NOTICES` ships with the crate and with every release archive,**
  and `tests/licences.rs` refuses a grammar outside a permissive allowlist. All
  forty-six are permissive: forty-three MIT, two Apache-2.0, one CC0-1.0.

### What a symbol is in a language that has no functions

- **Fourteen of the forty-six are markup, data or configuration, and their
  structure is their symbol set.** A YAML, TOML or JSON key, a Markdown heading,
  a Terraform block label, a Dockerfile stage, a Makefile target, a GraphQL
  type, a protobuf message or RPC, a SQL table or view, a CSS selector, an HTML
  element with an id — each with a kind that says which.
- **What they reference is files.** An include, an import, a source, a `FROM`, a
  stylesheet or script `src`, a Makefile prerequisite, the table a view selects
  from. A change to a base image or a shared module has a blast radius, and
  nothing in semlith could show it before.
- **Svelte and Vue contribute their template and say so.** Their grammars hand
  the `<script>` block back as raw text, so a component's methods are not
  symbols and nothing pretends otherwise.

### Fixed

- **C and C++ attributed every call to the file rather than to the function
  making it.** Their bundled queries tag the *declarator*, so a function's range
  stopped at its signature and "where is `helper` invoked" answered `main.c`.
  Live since 0.12.0. The supplement now spans the whole definition, and a
  general rule drops a definition that another of the same name *and kind*
  contains — same name and same kind, so a Rust `mod x` holding an `fn x` keeps
  both.
- **C++ captured no calls at all, C# captured no invocations, JavaScript
  captured no imports, PHP captured neither a require nor a function call, and
  Swift captured no calls.** Each now has the supplement its bundled query
  needed.
- **Elm recorded nothing about a declaration depending on another.** Its bundled
  query captures the name in a type annotation as a reference and the body of a
  declaration not at all, so `acquire = helper` produced no edge between them.

### Surface

- **`semlith languages` prints a `graph` column,** which the portal's About page
  and `semlith_languages` already showed. The About page's language card states
  the coverage rather than a count of exceptions.
- **No new command, tool, argument or schema.** `FORMAT_VERSION` does not move,
  no column is added, a 0.16.0 store opens under 0.17.0 and the reverse. The new
  languages' symbols appear on the next index pass of those files, as every
  graph fact does.

### What it costs

- **The binary more than doubles: 47.0 MiB to 111.3 MiB, +64.3 MiB (+137%).** Measured on
  macOS arm64 against a 0.16.0 build made with the same toolchain, both already
  symbol-light — the growth is parser tables, not debug information. OCaml alone
  is 12.6 MiB of it and the five largest grammars are 36 MiB. There is no
  ceiling by decision: the number is the deliverable. Per-platform release
  archive sizes are in the release assets for this tag.
- **Retrieval moved, and the move was measured rather than assumed.** Against
  0.16.0 on the same machine, the same corpus and the same question set: hit@1
  13 to 11, hit@3 18 to 18, hit@8 27 to 25. `wrong yes` stays 0, which is a
  gate. Four causes were found and measured one at a time; three were defects
  and are fixed above, and the fourth — a same-language preference for ambiguous
  edge targets — was tried, scored two hits worse, and reverted. The residual is
  attributable: this release adds several thousand words of documentation that
  legitimately answer the harness's concept questions, and those questions
  accept only code spans. Seven questions rank lower than in 0.16.0 and three
  rank higher; all ten are named in the release record.


## [0.16.0] - 2026-09-14

0.15.0 made the free product honest and cheap. It did not make it better at
finding things. This release spends the harness that release built on the
ranking itself, and reports what the harness said — including where it said no.

### The graph list stops being a set and becomes a ranking

- **Graph neighbours are ranked by personalised PageRank.** 0.15.0 expanded one
  flat hop from the top eight hits and weighted the result by the confidence of
  the edge that reached it. That treats every neighbour of every seed as equally
  related, so a symbol reached once from a weak hit ranked alongside one reached
  from three strong ones — a set, not a ranking. The walk is now seeded with each
  hit's own fusion contribution, splits a chunk's mass between the symbols it
  holds, and pushes it outward three rounds at 0.85 damping. Neighbours are still
  read one name at a time and are cached, so a name is queried once however many
  rounds run and only the frontier is ever held; `graph::MAX_NODES` still bounds
  it, and ambiguous edges are still refused.
- **A symbol question is answered with one evidence block.** `semlith symbol` and
  `semlith_symbol` return the definition, the resolved callers and callees, and
  the ring two hops out, together. That used to be three tool calls, two of which
  had to be made before the caller knew whether the first had found the right
  symbol. The second ring is walked only through first-ring names that are
  `extracted` or `resolved`: an ambiguous name is several unrelated definitions
  wearing one label, and expanding through one would put another symbol's callers
  into this one's context.
- **An edge records the line the call was written on.** `edges` gains a nullable
  `line` column, so "where is X invoked" returns the call rather than the
  enclosing definition, which can be hundreds of lines away. NULL on every row an
  older binary wrote, and a renderer prints nothing rather than falling back to
  the definition line — a wrong call site is worse than no call site.
- **A walk crosses a re-export.** `pub use x as y`, `export { x as y }`,
  `from x import y as z` and Go's aliased import become `aliases` edges, and
  `aliases` joins the kinds a path may follow. A walk that refused to cross a
  rename answered "not connected" about code that is connected. A re-export that
  does not rename adds nothing: there is no name change to cross.

### Search reads the query before it ranks the answer

- **An identifier and a question are weighted differently.** FTS5 is exact about
  a name and vague about a sentence; the embedding is the other way round, and
  both halves were being scored as though equally likely to know. An
  identifier-shaped query now weights the keyword list twice; a question-shaped
  one leaves the two level. The rule is one token of identifier characters,
  deliberately crude and entirely inspectable, and every surface reports which
  shape it read — a caller can only correct a misread shape if it can see that
  one happened. The harness says this is the single largest win in the release:
  without it, hit@3 falls from 17 to 13 and hit@8 from 25 to 20.
- **`prefer: code | docs | any`** is the correction, on the CLI, over MCP and on
  `/api/search`. It multiplies rather than filters, so `prefer: code` over a
  corpus of prose still answers with the prose.
- **The fused set is reranked by graph distance and freshness.** Constants, no
  model, no learned weights; every input is something the store already holds,
  and both are tiebreaks — the whole span is under 1.5x, asserted — so a chunk
  the query matched badly cannot climb over one it matched well.

### Two new tools, and a tool list that did not grow

- **`semlith read`** returns one span or one symbol and nothing around it: the
  second stage after a locate answer. A name with several definitions returns the
  list rather than choosing. Reads come from the store's chunks and never from
  disk, so the boundary that governs indexing governs reading.
- **`semlith pattern`** runs a tree-sitter structural query over the indexed
  files of one language — the questions a regex cannot ask. The grammar comes
  from the extractor's own table, so a language `pattern` accepts is one the
  graph accepts. An invalid pattern returns the parser's own message rather than
  an empty list, because a caller handed "no matches" concludes the code lacks
  the shape.
- **Twelve tools now fit the budget ten used to.** `tools/list` is 3 995 bytes,
  about 999 tokens, against 3 940 for ten tools in 0.15.0. What paid for the two
  new tools was the `items` schema on the array properties: `path`, `ext`, `lang`
  and `store` have only ever held strings and their names say so. The
  `readOnlyHint` annotations stayed — a client acts on those, and buying bytes by
  making every tool need an approval prompt is the opposite of what the budget is
  for.

### A store has one name

- **The portal drew store chips the search route then refused.** `/api/stores`
  reports the name the daemon registered — what a person typed, and what the
  chips are made of — while the fleet every route answers from derived its own
  label from the store directory's basename. The two agree for a store in
  `~/.semlith/stores/<name>`, where the directory *is* the name, and disagree
  for every store opened by path: clicking the chip returned "no store called
  work is open; these are: store". All three fleets the daemon builds — the one
  it starts with, the one the portal opens lazily, and the reader forwarded MCP
  calls answer from — now take their names from the registry, so `store:` means
  the same thing on every surface.

### The portal

- **Neither new tool gets a page, and that is the decision rather than an
  omission.** `read` already has a view: it is the Search page's second stage,
  where the button sits on the hit that raised the question with the span
  already in hand. A page of its own could only be started by retyping a
  coordinate you got from Search. `pattern` takes a tree-sitter query in
  S-expression syntax, which nobody writes from memory — a page for it is a box
  you can only fill by pasting from documentation, which is a worse manual
  rather than a view. Both tools work on the CLI and over MCP, where the caller
  is an agent that can write the query, and the Agents page lists both with what
  they are for. `tests/portal.rs` records the reasoning beside `start` and `mcp`,
  which are exempt for their own reasons.
- The Search page rebuilt to that design: the query-shape hint, file cards with
  span summaries, word-pill fusion badges, the provenance sentence, a signature
  strip, a line-number gutter, a read-whole-symbol control, and an ego-graph
  panel. The `Prefer` control is live rather than a disabled promise, and the
  shape hint is drawn from what the server actually ranked with rather than from
  a second classifier in the browser.
- Three bugs found by rendering the pages rather than reading the diff: image
  previews were handed a `blob:` URL the page's own CSP had always refused and so
  had never worked; the Read and Pattern views could let a slow earlier answer
  overwrite a newer one; and the graph canvas leaked an animation loop per visit.
- **The Languages page is gone.** Its list lives on About, where the design puts
  it. `semlith languages`, `semlith_languages` and `/api/languages` are
  unchanged.

### What the harness said no to

A third rerank factor — a lift for a chunk sitting inside a named definition —
was specified, built, measured and removed. In a code repository nearly every
code chunk sits inside a definition and nearly no prose chunk does, so it is a
second and blunter `prefer: code` applied to every query, including the ones that
asked for `prefer: docs`. It costs two hits at k=3, and `prefer-code-over-prose`
ranks first without it and third with it. It is recorded in the release's
iteration log rather than quietly dropped.


## [0.15.0] - 2026-09-14

The graph stops answering questions it cannot support, the search stops sending
the thing itself when it was asked where the thing is, and the ledger starts
recording the agents it exists to measure.

A study on 2026-09-14 measured all three: the graph was wrong about half the time
on "does A reach B", with nothing in the output to say so; a search reply cost 20
to 60 times the grep it replaced when the agent already knew the term; and the
`retrievals` table was empty on real installations, because the only thing that
ever wrote to it was the portal's own search box.

### A graph that says how much it knows

- **An edge's target is resolved, not matched by name.** `edges.dst` is a name,
  and a name is not an address: a store of any size holds four `get`s and seven
  `index`es, and every one of them used to come back as its own row,
  indistinguishable from the call the source actually makes. Each edge is now
  ranked against its candidates — the calling file's own definition first, then a
  definition whose file the source pointed at, then one in a file the caller
  imports, then the corpus holding only one definition of the name. One survivor
  is `resolved`; several are `ambiguous`, and every candidate carries the
  definition count so a renderer can say "4 definitions" rather than print four
  calls. An edge the syntax tree already settled stays `extracted`: a fact
  outranks a ranking. Both new values are computed when a query runs and never
  stored, so re-indexing a target cannot make them stale.
- **`edges.hint` records what the source said about where a call goes.** The
  module of a scoped call, the receiver of a method call, the object of a
  qualified Python or TypeScript call. The source almost always says more than
  the name, and none of it was being kept. Rust's supplementary query also stops
  emitting the path segment of a scoped call as a second `calls` edge —
  `store::edges_out()` is a call to `edges_out`, not to `store`, and that edge
  invented a call the source does not make and handed the path finder a module to
  walk through.
- **A path walks definitions, not names.** Refusing ambiguous edges is not enough
  on its own: on the 0.14.0 store every hop of `call_tool -> record_retrieval`
  resolved to exactly one definition and the chain was still false, because hop 3
  arrived at `search` in `lib.rs` and hop 4 left from `search` in `routes.rs`.
  Each hop true, the chain not. A node in the traversal is now a definition, and
  a chain may only leave from the definition it arrived at. The false chains that
  are still false — `search_in` and `is_image` to `record_retrieval` — now answer
  "not connected within 6 hops by resolved edges", and a path that does exist
  still answers with nothing to qualify it. The other two pairs the study named
  became genuinely connected in this release, because this is the release that
  made every surface record a retrieval; the question set carries the measured
  chains and the reasoning.
- **`--all-edges` walks the old way and says what it found.** Both endpoints on
  every hop with file and line, a seam drawn where the chain changed subject, a
  trailer whose four confidence counts add up to the hop count and which names
  the ambiguous names crossed, and one line: "A hypothesis, not a finding."
  `--strict` states the default out loud and wins when both are given. One
  renderer serves the CLI, the MCP reply and the portal, so the three cannot
  describe one answer differently.
- **`semlith neighbors` collapses and hides.** Callees to a name with several
  definitions are one row carrying the count, because four rows saying `get` read
  as four calls and the symbol makes one. Targets the store holds no definition
  for are counted rather than silently omitted. `--all` expands both: "semlith
  shows no callees" and "everything this calls is outside the index" are
  different facts.
- **Search expansion follows only the kinds that mean "depends on"**, skips
  ambiguous names, and weighs a chunk reached through a resolved edge above one
  reached by a bare-name match. Following `defines` and `contains` pulled in
  every symbol that shared a file with a hit, which diluted the two lists that
  had answered the question.

### A search that answers where

- **`semlith_search` answers with locations by default.** A locate row is the
  store-relative path, the line span, the enclosing symbol and its kind, the
  lists that found it, provenance when the graph reached it, whether the file has
  changed since it was indexed, and one line of the text — grouped by file and
  cut to a `max_tokens` budget that states `truncated: 8 of 23` when it cuts. An
  agent that already knows the identifier wants the address, not the building:
  the study measured a warm reply at 4.9–7.2 KB at `k=8` against 100–300 bytes
  for the grep it replaced. **This changes what an MCP client gets back.**
  `format: "excerpt"` returns exactly what 0.14.0 returned, and the CLI is
  unchanged — a person reading a terminal is not paying by the token.
- **Every hit says whether its file has moved under it.** One `stat` per distinct
  path, the current size and mtime against what the store recorded. Deliberately
  conservative, so a `touch` with no edit reads as stale: a false "check this"
  costs a reread and a false "this is current" costs a wrong quotation.
- **`tools/list` is 3 940 bytes with one store open, from 8 634.** Every agent
  paid the old one once per session before asking anything, and most of it was
  advice a model either already knows or will not follow from a schema.
  Descriptions are one sentence each, `title` annotations are gone — the portal
  falls back to the description — and the language list moved to a tenth tool,
  `semlith_languages`, because it is a fact about the build and can be stated
  once rather than read by every agent every session.

### A ledger that records the user it exists for

- **Every retrieval is recorded, from every surface.** The write moved out of
  `routes.rs` into `src/ledger.rs`, and stdio MCP, the daemon's `/mcp` endpoint,
  the CLI and the portal all call it — so a search from the command line and the
  same search from an agent are counted the same way rather than nearly the same
  way. A row says which client asked, using the name the client gives itself in
  the MCP handshake (`claude-code`, `cursor`, `cli`, `portal`), and which session
  it belonged to. Graph answers are recorded against the honest denominator: the
  bytes of every file a grep for that name would have made you read. A retrieval
  that found nothing is recorded and credited nothing, because a ledger that
  remembers only its successes is a marketing document.
- **Recording is on by default, and `semlith start --ledger` is removed.** This
  reverses what 0.12.0 through 0.14.0 said, and the reversal is the point. Those
  releases stated that a local tool which starts logging without being told is
  not different from one that phones home. What that principle bought was a
  ledger nobody switched on: it measured nobody, so the savings figure had no
  denominator and the audit trail had no rows. The principle that actually holds
  is narrower and every clause of it is checkable — the rows never leave the
  store they were written into, the daemon says on every start that it is
  recording and names the flag that stops it, and erasing every row is one
  `DELETE`. `--no-ledger` stops a session, `SEMLITH_LEDGER=0` stops a machine,
  and the daemon prints `ledger: recording (local only; --no-ledger to stop)` or
  `ledger: off for this session` every time it comes up.
- **Both sides of a ratio are counted with the store's own tokenizer.** The same
  `tokenizer.json` the embedding model already loads, out of the same cache,
  under the same pinned digest. Four characters per token remains the fallback
  for a session that never loaded a model — a graph-only session never does — and
  the row says which counted it, so rows counted two different ways are never
  summed. `tokenizers` is now named in `Cargo.toml`; it was already in the tree
  under fastembed, on the same precedent as `image` and `getrandom` there.
- **`semlith ledger --verify` re-walks the chain** and exits non-zero on a break,
  naming the first row that does not verify. **`semlith stats` gains one line:**
  tokens not read, over how many of how many retrievals, with the coverage and a
  `measured` or `modelled` tier. It does not deduplicate files across one
  session's retrievals, so it is an upper bound, and the line names its tier
  rather than implying precision it does not have.
- **Four nullable columns on `retrievals`** — `session`, `tool`, `stale_hits`,
  `tokenizer` — added by an `ALTER TABLE` that runs on open. The hash chain is
  versioned by the row rather than by the store: `tool` is NULL on every row
  written before 0.15.0 and set on every row written since, which is what picks
  the formula. A store holding rows of both kinds verifies end to end, because a
  verify that reported every 0.14.0 ledger as broken would be worse than no
  verify at all.

### A number behind every retrieval claim

- **`tests/retrieval.rs`**, `#[ignore]`d like the other model-downloading tests.
  It runs a fixed set of 41 questions with ground-truth spans from
  `tests/fixtures/retrieval/questions.yaml` — the asker who knows the identifier,
  the asker who knows only the idea, and the asker whose question only the graph
  can answer — and prints hit@1, hit@3, hit@8, bytes per answer, the graph list's
  marginal contribution and the wrong-yes count for `path`. It asserts wrong-yes
  is zero and `tools/list` is under 1 000 tokens. The question set was committed
  before the work it measures, and its spans are line ranges in the 0.14.0 merge
  rather than in the tree being edited to answer them. Run it with `cargo test
  --release --test retrieval -- --ignored --nocapture`.

### Removed

- **`semlith start --ledger`.** The flag now asks for the default, and it is
  removed rather than kept as a no-op: a script that passes it fails at parse
  time and is corrected once, where a flag that silently meant its opposite would
  go on reading as though it were switching something on.

  **This is a break in the covered surface.** `docs/compatibility.md` records it,
  along with the two changes of default — the ledger recording without being
  asked, and `semlith_search` answering with locations where an MCP client
  previously received excerpts.

### Notes

- **Existing stores open unchanged, and `format_version` stays 2.** The five new
  columns are nullable and added by an `ALTER TABLE` beside the
  `CREATE TABLE IF NOT EXISTS` batch every open already runs. A 0.14.0 binary
  opens a 0.15.0 store and never asks for them; a 0.15.0 binary reads a 0.14.0
  store with a NULL hint on every edge and resolves it exactly as 0.14.0 did,
  filling the hints in for a file on the next `index` pass that touches it. The
  hint is a tie-breaker, so its absence costs the ranking a tier rather than an
  answer.

## [0.14.0] - 2026-09-14

Every finding of the security audit of 0.13.0, closed in one release, each with
the test that would have caught it. The restrictions *are* the release:
`docs/compatibility.md` records the four that break something 0.13.0 did, with
the way back for each, and `docs/security.md` is the user-facing version of what
semlith now refuses.

The prebuilt Linux binary also starts on Debian 12 again, which it has not since
0.10.0.

### Nothing else on this machine can act as you

- **H2, L6 — the portal session moved from a cookie to a request header.** Every
  port on `localhost` is the same site, so `SameSite=Strict` never separated
  semlith from a page served by anything else on `127.0.0.1`. The token now
  travels as `Semlith-Token`, which a browser attaches only for this page and
  cannot set on an `<img>`, a form or a stylesheet. The page takes it from the
  printed URL, keeps it in `sessionStorage`, and removes it from the address bar.
  A write additionally needs a JSON content type and, from any client that sends
  fetch metadata, `Sec-Fetch-Site: same-origin`; both are checked before the
  token, so a cross-origin page cannot tell a right guess from a wrong one. The
  query-string token opens nothing. The page and its own static assets are now
  served without a credential, because a browser attaches no header to a
  stylesheet.
- **M1 — the token comes from the OS random source.** It was a blake3 hash of
  the clock, this process's id and the address of a fresh allocation, none of
  which is a secret. A wrong token is answered after 250 ms, doubling to four
  seconds past twenty refusals in a minute, on a thread of its own so the
  throttle cannot become the denial of service it prevents.
- **M9 — a panicking route costs one request.** It used to kill its worker
  permanently and poison every lock it held. The handler is wrapped, a panic
  answers 500, a worker that ends is replaced, and every lock on shared state
  recovers rather than expecting.
- **L1 — what one client can hold is bounded.** The request head is read on its
  own and every refusal decided from it, so a refused request never has its body
  read into memory; a thousand cross-origin attempts leave the daemon's resident
  memory where it started. Connections are capped at 32, a request has ten
  seconds to arrive in full, a streamed response leaves the worker pool, and the
  Files route refuses an offset past ten thousand rather than allocating it.
- **L2 — an `Mcp-Session-Id` from a client is accepted only as the sixteen hex
  characters the server produces**, and anything else is replaced rather than
  reflected into a response header.

### Nothing you did not write decides what semlith answers with

- **M2 — a store semlith did not create is opened only after `semlith trust`.**
  A `.semlith` can arrive inside a repository, and a store is what semlith
  answers from. The refusal names both `semlith trust` and `semlith adopt`;
  `--store` still opens anything. `daemon.json` is read only from a trusted
  store, only when it is mode `0600`, owned by you, naming a live process and
  carrying a 64-hex token. Every connection opens with `trusted_schema` off and
  SQLite's defensive mode on, and refuses writes until a write path asks.
- **M7 — the model weights are pinned to a commit and a digest.** All three
  repositories, sixteen files, recorded in `docs/models.md` with the commit URLs.
  A file that does not match is refused by name with both digests printed. A
  model cache another account owns or can write to is refused naming the fix.
- **L3 — the parsers are bounded.** An image whose header claims more than 64
  million pixels is refused before a decoder allocates for it, a tree-sitter
  parse gives up after two seconds, and the index loop opens each file once and
  reads through a capped reader from that handle.
- **L4 — `/api/image` canonicalises before it looks up**, so an indexed name that
  now points somewhere else is a 404 rather than a read, and everything after is
  decided from one open handle.

### What a leaked agent key gets

- **M6 — the agent-facing index tools work inside a boundary**: the store's
  registered roots or the home directory, never a credential directory and never
  a file named like a credential. Ten directories, thirteen name patterns, one
  table. The hidden-file rule now applies to an explicitly named path too, which
  is how `~/.ssh/id_rsa` used to walk past every rule the walk applied. Every
  refusal is named with the rule that refused it. `semlith index` on the command
  line keeps the deny-list and loses the boundary, and `--include-secrets` turns
  the deny-list off for that run.
- **M6 — `semlith add` refuses an address that is not on the public internet**,
  at every hop: loopback, RFC 1918, link-local, carrier-grade NAT, unique local.
  `SEMLITH_ADD_ALLOW_PRIVATE=1` opts back in.
- **M4 — the agent key stops travelling.** Every stanza names
  `${SEMLITH_AGENT_KEY}`, which the shell block `semlith setup` writes exports by
  reading `~/.semlith/agent.key` at shell start — so no configuration file
  carries it and a rotation needs nothing rewritten. It never reaches a command
  line, `/api/agents` no longer returns it, and `POST /api/agents/reveal` hands
  it over once when somebody presses the button. A config file that still carries
  an old key is rewritten through a temp file created with the original's mode. A
  rotated key expires after fifteen minutes rather than when the daemon exits.

### On disk

- **M5 — what semlith writes is readable by its owner and nobody else.** Every
  directory it owns is created `0700` and narrowed on every open if something
  loosened it; `store.db`, the vector shards, `registry.json`, `agent.key` and
  `daemon.json` are `0600`, created with their mode rather than chmod'ed after.
  Nothing is ever widened. `semlith stats` and the Stores page report a store
  other users can read.
- **M3 — the PATH line `semlith setup` writes is a shell word.** It was inside
  double quotes, which expand `$(…)`, backticks and `$VAR`, so a crafted
  `SEMLITH_HOME` put a command in a file the shell runs at every start. Now
  single-quoted for POSIX shells, escaped for fish, and doubled for PowerShell; a
  home containing a newline is refused naming the variable.
- **L5 — the registry's temp file carries this process's id**, `Registry::dir_of`
  sanitises its argument, and a run with neither `HOME` nor `SEMLITH_HOME` is an
  error naming both rather than a store written into the working directory.

### The release itself

- **#57 — the prebuilt Linux binary starts on Debian 12, Ubuntu 22.04 LTS, RHEL 9
  and Amazon Linux 2023 again.** It needed glibc 2.39 since 0.10.0. The route
  recorded in the workflow — build on an older runner — could not work: the ONNX
  Runtime `ort` downloads references `__isoc23_strtol@GLIBC_2.38`, and a linker
  cannot satisfy a reference to a symbol version the target libc does not have.
  So the Linux binaries stop linking it: they load `libonnxruntime.so` from
  beside themselves, and the release packs Microsoft's own ONNX Runtime — whose
  floor is glibc 2.27 — into the archive, verified against the checksum GitHub
  publishes with it. `install.sh` and `semlith upgrade` place both files. Every
  other build, `cargo install` included, is unchanged. The floor is now asserted
  over the packaged pair and the job fails above glibc 2.35.
- **H1b — `semlith upgrade` has one origin and no way to be told another.** The
  override is compiled out of every build without `debug_assertions`, and
  `install.sh` pins the same origin with no variable at all.
- **H1c, H1d — the download is bounded and the archive is unpacked in this
  process.** The archive read stops one byte past 256 MiB and `SHA256SUMS` past
  64 KiB; the tag is checked against the shape of a version before it reaches a
  URL or a path, including whatever a redirect landed on; `flate2` and a tar
  reader replace `Command::new("tar")`, which was a program chosen by `PATH` on
  the one code path that replaces the running binary. `owned()` canonicalises
  both sides and writability is `access(W_OK)` rather than the owner's bits.
- **M8 — `release.yml` grants `contents: write` to the one job that uploads**,
  and nothing at workflow level: the build jobs held a token with push rights
  while compiling a dependency tree. CI gains a leg that builds the
  `rust-version` the crate declares, which nothing had ever checked — and it
  failed on its first run, because that number was wrong: tree-sitter 0.27 has
  required Rust 1.90 since 0.12.0, so the declared floor is corrected from 1.89
  to 1.90. Nobody on 1.89 loses anything they had; they could not build 0.12.0 or
  0.13.0 either, and what they got was a dependency error rather than a clear
  floor.
- **L7 — `install.ps1` sets TLS 1.2 before its first request**, which is what
  Windows PowerShell 5.1 needs to reach github.com at all.
- **I1, I2, I3 — `SECURITY.md` describes the release that exists.** The
  supported-versions table named a version two behind; the network section now
  lists the four outbound requests semlith makes and names `cdn.pyke.io` as the
  build-time ONNX Runtime source that `ort-sys` hash-pins. `/api/about` no longer
  reports the pid. The `unsafe` inventory is in `AGENTS.md` with the reason for
  each site.

### Added

- `semlith trust <dir>` records a store outside the store home as one you have
  agreed to open, and `semlith trust --list` prints what is trusted. Nothing is
  moved; `semlith adopt` is still the command that moves a store.
- `semlith index --include-secrets` indexes what the deny-list otherwise refuses.
- The portal's Privacy page carries a **Rules** section: one row per rule this
  release adds, each with the daemon's own check of it. The Stores page offers
  Trust beside a store that is open without having been trusted and reports one
  other users can read; the Agents page shows the key masked behind Reveal; the
  Index page lists refused paths with the rule that refused each.
- `docs/security.md`, the user-facing version of what semlith refuses, and
  `docs/models.md`, the pinned commits and digests with the commands to check
  them yourself.

## [0.13.0] - 2026-09-13

The portal becomes the product's own design, agents get an endpoint they can
keep in a config file, and a query can find a picture.

### Added

- **MCP over HTTP, at `http://127.0.0.1:7365/mcp`.** A client that would rather
  hold a URL than spawn a process now can. The same `mcp::answer` the stdio
  server runs answers it, behind the same loopback bind, `Host` allow-list and
  absent CORS the portal enforces, and `semlith mcp` over stdio keeps working
  exactly as it did.
- **A persisted agent key, in `~/.semlith/agent.key`.** 32 bytes from the OS
  random source, written once with mode 0600 and never reminted implicitly, so
  a stanza carrying it is written once and keeps working across daemon
  restarts, upgrades and portal token rotations. It authenticates `/mcp` and
  nothing else: every `/api/*` route still requires the per-run session token,
  so a credential sitting in a client's configuration file cannot reach the
  rotate, adopt or upgrade routes. Pressing Rotate on the Privacy page no longer
  disconnects a connected agent, because the two credentials have separate
  lifetimes and separate reach.
- **`semlith key show` and `semlith key rotate`.** Show prints the key and the
  stanza around it. Rotate mints a new key, tells a running daemon so the
  endpoint takes it up, keeps the previous key valid until that daemon exits so
  a session already open finishes, re-registers Claude Code through its own CLI
  and names every other client that needs the new stanza. `--now` drops the
  previous key immediately.
- **A rotation carries the key into the files that hold it.** `semlith key
  rotate` and the portal's Rotate key button rewrite every client
  configuration file on this machine that already carried the old key — each
  client's documented path, plus the project-scoped files beside wherever the
  daemon was started — and both then list what they changed. A file is touched
  only when the exact old key appears in it, it is replaced through a
  neighbouring temporary file rather than in place, and no file is ever
  created. Rotating used to leave every configured client authenticating with
  a key the daemon had stopped accepting.
- **Bulk forget, and deleting a store.** The Files page carries a checkbox per
  row and forgets the selection in one call, reporting how many files and
  chunks went and naming anything selected that was never indexed;
  `/api/forget` takes `paths` as well as `path`, and one path answers exactly
  as it did. `semlith drop <store>` and the Stores page's Delete remove a
  store's vectors, chunks, graph, ledger and registry entry. The corpus is not
  touched. A store held by a running daemon is closed through it: the watcher
  stops and releases its lock, the readers are dropped, and only then are the
  files removed — so the daemon loses a store rather than its life.
- **An index run says what it is doing.** The stream carries a line before the
  writer reaches the job — it is one thread, and it finishes what the watcher
  is doing first — and then a line per file with what happened to it:
  indexing, unchanged, skipped or removed. Only the files being embedded used
  to be reported, so a re-index of an unchanged corpus said nothing at all
  between "started" and "done", which reads as a hang. The Index view shows
  the outcome, the running chunk count and the rate beside each path.
- **A request no longer waits for the watcher.** The catch-up pass a store
  runs when the daemon starts steps aside the moment anything is queued, and
  finishes itself when the queue is empty again — so the first index from the
  portal on a cold store begins in about 200ms rather than after the whole
  tree. Shutdown interrupts it too.
- **Pause and stop an index run.** Start becomes Pause while a run is on, and
  Stop asks first: stopping undoes everything the run embedded, so the store is
  exactly as it was before it started and the next attempt begins at 0%. A
  half-indexed corpus is worse than none, because nothing in the store says
  which half it is. `POST /api/index/control` takes `pause`, `resume` or
  `stop`; the run is asked at each file boundary, never inside a file. A stop
  asked for while the job is still queued is answered from the queue itself, in
  about a millisecond, because nothing of it has run. A run longer than the
  writer's time slice is re-queued behind whatever the watcher had waiting and
  carries on by itself, on the same stream: the reader is never asked to press
  the button again, and a stop undoes every slice of the run rather than the
  one that happened to be going.
- **An endpoint switch.** `semlith start --no-mcp-http` starts with `/mcp`
  closed, and the Agents page starts and stops it while the daemon runs.
  Closing it drops the route, not the daemon: the stores stay open, the watcher
  keeps running and the portal is unaffected.
- **Image search.** `.png`, `.jpg`, `.jpeg`, `.webp` and `.gif` files are
  embedded locally with CLIP ViT-B/32 into a second vector space beside the text
  index, and a text query is embedded with the matching text encoder, so a
  sentence such as "the architecture diagram with the queue" finds the picture.
  An image hit carries its path and pixel size where a chunk carries a line
  range, in the CLI, in `--json`, over MCP and in the portal, which previews it
  inline. It is not OCR: an image is matched by what it depicts, and a dense
  text screenshot ranks poorly. The two model files are fetched on the first
  image a store indexes rather than at start, go to the same cache as the text
  model, and `--airgap` refuses them by name — a store that never holds an image
  never downloads them.
- **Sorting and pagination on every table the portal renders.** One component
  behind all of them, so a table cannot gain sorting on one page and not
  another. The Files table sorts and pages on the server, so ordering a column
  orders the whole store rather than the rows that happened to be loaded, and
  the silent truncation at 500 files is gone.
- **An `indexed` column on the Files page**, and a header that states files,
  formats and stores from the store's own queries rather than from the rows on
  screen. The Stores page gains the same kind of measured totals: lines across
  every indexed file, how many formats they span and how many readers are in
  use.

### Changed

- **The portal is rebuilt against its design.** The Graph page draws symbols as
  labelled rounded boxes on a full-bleed canvas with arrowheads, solid edges for
  extracted and dashed for inferred, the selection in accent with its
  neighbours lifted, a floating legend, edge-kind filters and a hover card
  naming a symbol's kind, file, store and caller and callee counts. Stores,
  Index, Agents, Ledger, Privacy and About are rebuilt to match. Type, spacing,
  line height, motion, hover and focus all come from one token block rather
  than from each component, and every page has one scrolling region, so a
  header no longer scrolls away with the content under it.
- **The product is written "Semlith" in prose**, and stays lowercase wherever it
  is an identifier: every command, every MCP tool name, `~/.semlith`, the crate
  and the binary. A command inside a sentence is set in mono, which is what
  makes the difference read as a rule rather than as a typo.
- **The Linux prebuilt binaries print their glibc floor**, so the number is in
  the build log and the release notes rather than discovered on someone's
  server. Lowering that floor was attempted for this release and did not work:
  building on a 22.04 runner fails to link, because the prebuilt ONNX Runtime
  that `ort` downloads references `__isoc23_strtol` and
  `std::__cxx11::basic_string<wchar_t>::_M_replace_cold` — glibc 2.38 and a
  newer libstdc++. The floor is the vendored library's, not this crate's, so
  only building ONNX Runtime from source can move it.
  [#57](https://github.com/semlith/semlith/issues/57) stays open with that
  evidence, and `cargo install semlith` builds against whatever glibc the
  machine has in the meantime.
- **`initialize`, `tools/list` and `ping` answer with no store open.** An agent
  connecting to a fresh install is told which tools exist rather than that the
  daemon has nothing to serve.

### Removed

- **`semlith impact`, the `semlith_impact` MCP tool and `GET /api/impact`.**
  Reverse reachability leaves the free product whole rather than in pieces — the
  Impact page, the Graph rail's blast-radius action, the Search page's link to
  it, `Fleet::impact_in` and `graph::impact` go with them, and the advertised
  tool count drops from ten to nine. It returns in 0.14.0 as a paid surface.

  **This is a break in the agent-facing surface.** An agent with
  `semlith_impact` in a saved prompt or a committed `.mcp.json` breaks on
  upgrade, and there is no shim. `semlith symbol`, `semlith neighbors`,
  `semlith path` and their three MCP tools are unchanged.

### Fixed

- **A tooltip inside a table was unreadable.** It was drawn as a `::after` on
  the element it described, and `.table-wrap` carries `overflow: auto`, so a
  scroll container clipped it — the Files page's path tip, which is the reason
  the feature exists, was the one that could not be read. There is now one
  tooltip for the whole portal, in a fixed element outside every scroll
  container, which flips rather than overflowing the viewport and answers
  keyboard focus as well as the pointer.
- **The Index page painted an empty bordered box.** `.note` was declared twice
  — inline in one place and as a padded card in another — and the later
  declaration won for every user of the class. `.pill` had the same defect. Both
  are now declared once.
- **`--airgap` could have fetched a model.** The check asked whether the model
  cache held anything rather than whether *that* model was in it, so a machine
  with the text model pre-seeded would have downloaded CLIP on the first image
  it indexed. It now asks about the model it is being asked to load.
- **A route that no longer exists answers 404** rather than 405. A removed
  route reading as "wrong method" is an invitation to go looking for the right
  one.
- **The install script's progress bar, properly this time.** 0.12.0 claimed to
  have fixed this by resolving the release URL's redirect first. That was the
  wrong diagnosis and the fix was close to a no-op: measured against the real
  16 MB asset it took the bouncing `#=O=-` frames from 77 to 74. The cause is
  not redirects. curl's `--progress-bar` draws that indicator for as long as it
  does not know the transfer size, and over HTTPS that is the whole connect,
  TLS and header phase — 72 of 100 frames on a request with no redirects at all
  and a `Content-Length` present. So curl's meter is off now and the installer
  draws its own bar from the size the `HEAD` already reports: zero bouncing
  frames, a bar that moves from 0% to 100%, and a failed download still fails
  the install rather than showing a finished bar over a truncated file.

## [0.12.0] - 2026-09-13

The store learns the shape of the code in it, and search uses it.

### Added

- **A code graph, extracted on the same pass that re-embeds a file.** Symbols
  and the `defines`, `calls`, `imports`, `references` and `contains` edges
  between them, read out of the syntax tree by tree-sitter, for Rust,
  TypeScript, Python, Go, Java and C. It hangs off the blake3 hash-change path
  that already drives re-embedding, so an edit under `semlith start` updates the
  graph in the same pass that updates the vectors. There is no build step and no
  artifact that can quietly go stale — which is the failure every snapshot-based
  code graph has, and the reason this one is not a snapshot.
- **Extracted or inferred, on every edge.** A call whose name the file also
  imports was resolved by the file itself; a bare name match was not. Two
  functions called `new` in different modules is the normal case in real code,
  not a corner case, so the difference is recorded and shown everywhere an edge
  appears. Nothing presents the second as the first.
- **`semlith symbol`, `semlith neighbors`, `semlith path`, `semlith impact`**, and
  the same four as the MCP tools `semlith_symbol`, `semlith_neighbors`,
  `semlith_path` and `semlith_impact`. Where a symbol is defined; what calls it
  and what it calls; the shortest chain of edges between two symbols; and what
  breaks if this one changes. `impact` is the answer to the most expensive
  mistake an agent makes on a real codebase — patching the call site that was
  reported and leaving every sibling caller broken.
- **Graph-aware search.** The top vector and keyword hits are mapped to the
  symbols in them, expanded one hop, and the chunks those neighbours live in
  become a third ranked list fused at the same weight as the other two. It costs
  no embedding and no model call, and it reaches the case neither existing list
  can: a concept spread across files that share no vocabulary. Every hit now
  says which lists found it — `v`, `f`, `g` on the command line — so a result the
  graph alone reached is legible as a neighbour of a match rather than a match.
- **A Graph page and an Impact page in the portal.** The graph on a canvas with
  a force layout that can be paused, panned, zoomed and dragged, beside a rail
  carrying the selected symbol's callers, callees and chunks. Reverse
  reachability as a table and as rings by hop, with a path finder. Both are free
  on every tier, now and after 0.13.0 makes the product paid.
- **An opt-in retrieval ledger.** `semlith start --ledger` records every query an
  agent ran into a hash-chained `retrievals` table inside the store: the query,
  the client, the hits, the excerpt tokens they actually read and the whole-file
  tokens a grep loop would have cost. Each row carries the hash of the row
  before it, so an edited or deleted row is detectable rather than merely
  unlikely. `semlith ledger --last N` prints it, the Ledger page shows the
  totals and the measured ratio, and none of it needs a key or leaves the
  machine. It is off unless asked for: a local tool that starts recording what
  you searched for without being told to is not meaningfully different from one
  that phones home.

### Fixed

- **The install script's progress bar.** `curl -L --progress-bar` draws a bar for
  every hop of a redirect, and a hop carries no content length, so curl fell
  back to its bouncing `#=O=-` spinner. A GitHub release URL always redirects,
  so every install showed that before the real bar arrived, and a working
  download looked like line noise. The final URL is resolved first, which gives
  one request against a known size and one bar from 0% to 100%.

### Notes

- **Existing stores open unchanged.** `format_version` stays 2 and nothing
  migrates: the new tables are created by the same `IF NOT EXISTS` batch every
  open already runs, so a store written by 0.11.0 opens with an empty graph and
  fills it on the next `index` pass, and a store written by 0.12.0 still opens
  under 0.11.0. Both directions are tested against the released 0.11.0 binary.
  `docs/compatibility.md` explains why the number did not move.
- **Measured.** Extraction costs 98 ms over 589 KiB of source producing 757
  symbols and 5,536 edges — 0.17% of the 58 s that corpus takes to index, because
  embedding dominates and tree-sitter is fast. The six grammars add 4.6 MB to
  the binary, 38.6 MB to 43.2 MB.
- **Six languages carry edges.** Everything else is searchable exactly as
  before, with no symbols. The About page says which is which.
- **Everything in this release is free on every tier, permanently.** 0.13.0
  introduces paid tiers by adding views above these, never by locking one.

## [0.11.0] - 2026-09-12

The rest of a real archive, and a way to put something into a store that was
never a file on the disk.

### Added

- **EPUB, RTF, `.eml` and `.mbox` readers.** A book is read as its chapters in
  the order the spine gives, which is not the order the filenames sort in — so a
  book no longer opens on its copyright page. An RTF document is read as the
  text a word processor would show, with font and colour tables, style sheets,
  embedded pictures and revision metadata skipped whole and `\'hh` and `\uN`
  escapes decoded. A message is read as its `From`, `To`, `Cc`, `Date` and
  `Subject` followed by its body: the `text/plain` part of a multipart, or the
  HTML part run through the existing HTML reader when there is no plain one.
  Headers are unfolded and RFC 2047 encoded-words decoded, so a subject with an
  accent in it is searchable by the word rather than by `=?utf-8?Q?`. An
  attachment is named and never decoded. An `.mbox` is every message in the
  file, each one marked with its own subject. None of it adds a dependency: an
  EPUB is a ZIP of XHTML, so it costs the archive reader and the HTML scanner
  that were already here, and the other two are hand-written scanners.
- **`semlith add <URL>`**, on the CLI, as the `semlith_add` MCP tool, and as a
  URL field on the portal's Index page. Fetches one https URL into the store's
  own `downloads/` directory and indexes it through the readers that already
  exist — a web page, a PDF such as an arXiv paper, or a file on GitHub, whose
  `/blob/` link is rewritten to the raw file it displays. The directory is
  registered as a root of the store, so `semlith start` keeps what was added
  current.
- **Twenty-one more languages for `--lang`**: zig, dart, elixir, terraform,
  powershell, julia, fortran, r, perl, dockerfile, makefile, vue, svelte, proto,
  graphql, nix, clojure, erlang, elm, groovy and objective-c, bringing the table
  to 46. Two of them have no extension to match on, so a language may now be
  identified by filename as well: `--lang dockerfile` finds a bare `Dockerfile`
  and a `Dockerfile.prod`, and `--lang makefile` finds `Makefile` and
  `GNUmakefile`.
- **A Languages view in the portal**, listing all 46 with the extensions and
  filenames that make each one up, read from the same table the filter uses.

### Changed

- The portal's Files view shows a language for a file that has no extension,
  where it previously showed nothing.

### Security

- `semlith add` is the first outbound connection semlith makes that is not the
  model download or `semlith upgrade`, and it holds to the same rules. It is
  https-only and refuses plain http rather than silently upgrading it; it
  refuses a redirect that leaves https and a chain longer than five; it caps a
  body at 32 MiB; it refuses a content type no reader handles, cross-checking
  the declared type against the first bytes; it never sends a credential; and
  under `--airgap` it refuses before a socket is opened. The path it writes to
  is derived from the URL, so escapes are decoded before the path is split,
  every segment is sanitised, and the result is checked to be inside the
  downloads directory before anything is written. Nothing is crawled and nothing
  is re-fetched. See [#50](https://github.com/semlith/semlith/issues/50).

## [0.10.0] - 2026-09-12

One command on a fresh machine. No Rust toolchain, no package manager, nothing
installed first — and on Linux, no OpenBLAS and no OpenSSL either, because the
binary no longer needs them.

### Added

- **`install.sh` and `install.ps1`**, at the root of the `main` branch and
  reachable from `raw.githubusercontent.com`. Each detects the machine's
  target, resolves the newest release through the `releases/latest` redirect
  (`SEMLITH_VERSION` pins one instead), downloads the archive with a progress
  bar, verifies it against the release's `SHA256SUMS` before writing anything,
  unpacks into `~/.semlith/bin`, and hands off to `semlith setup`. A failed
  download or a bad checksum leaves nothing behind: no bin directory, no
  partial file outside a temp directory removed on exit. Intel macOS gets the
  ONNX Runtime explanation and no partial install.
- **`semlith setup [--yes]`**: a guided terminal flow that puts
  `~/.semlith/bin` on `PATH` for your shell, pre-downloads the embedding model
  so the first `index` is not a silent wait, registers semlith with the agents
  you pick — Claude Code through its own CLI, every other client by printing
  the stanza and the config path — and ends by running the installed binary's
  `--version`. Every step is idempotent and reports what is already done, so it
  is the repair command as well as the install one. `--yes` takes the default
  at every prompt and needs no terminal, so a script or an agent can install
  semlith unattended.
- **`semlith upgrade [--check] [--version <tag>] [--airgap]`**: fetches the
  newest release for this machine, verifies it against `SHA256SUMS`, and swaps
  the binary by renaming the old one aside and the new one into place — the one
  sequence that works on Linux, macOS and Windows alike. `--check` prints both
  versions, changes nothing, and exits 10 when an upgrade exists. It refuses
  under `--airgap` before opening a connection, refuses a binary it did not
  install, and never runs unprompted: no startup check, no timer, no banner.
- **Portal parity.** The welcome screen and the Agents view gain an "Install and
  setup" panel: both one-liners with copy buttons, a row per setup step with
  what it found, whether the bin directory is on `PATH`, the installed version,
  and Check-for-updates and Install buttons that only ever fire on a click. The
  panel reads `/api/setup`, which is `setup::status()` — the same function the
  terminal prints — so the page cannot claim `PATH` is set up when it is not.

### Changed

- **The Linux binary needs nothing but glibc and libstdc++.** fastembed moves to
  `ort-download-binaries-rustls-tls` and hf-hub to its ureq-only feature set,
  which takes reqwest, tokio and native-tls out of the build entirely — 607
  lines leave `Cargo.lock`. The release workflow now reads the built binary's
  `NEEDED` entries with `readelf`, prints them, and fails on `libssl`,
  `libcrypto` or `libopenblas`, so this cannot regress quietly.
- **The OpenBLAS instruction is gone** from the README, `CONTRIBUTING.md`,
  `AGENTS.md` and both workflows. turbovec 1.0.0 dropped its BLAS dependency and
  the documentation had not caught up: the step had been unnecessary for a
  release already.
- **The README's Install section leads with the two one-liners.** Homebrew,
  winget and Scoop are listed as coming; `cargo install` and the release archive
  are kept below as alternatives. The release notes' install text is now lifted
  out of the README between markers, so the two cannot drift apart.
- **One new runtime crate**: cliclack 0.5.6, for the prompts, the spinner and
  the progress bar. `sha2` and `ureq` are now named directly and were already in
  the tree through hf-hub, so neither adds anything to the build.

### Documentation

- `docs/compatibility.md` now covers the install script URLs and the
  environment variables they honour, the release archive layout both they and
  `semlith upgrade` read, `semlith setup --yes`, and `semlith upgrade --check`'s
  exit codes. `SEMLITH_RELEASES_ORIGIN` is listed as explicitly not covered: it
  redirects the release lookup for the tests and is not a way to self-host.

## [0.9.0] - 2026-09-12

A store no longer has to live inside the repository it indexes, and a portal in
your browser shows you what is in it. `semlith start` is one process that owns
every store, keeps them current as you save, and serves that page on
`127.0.0.1` — which also ends the choice between a watcher keeping a store
current and an agent being able to write to it.

### Added

- **A store home.** `semlith index` with no flags now creates
  `~/.semlith/stores/<name>` and records the directory it indexed in
  `~/.semlith/registry.json`. `SEMLITH_HOME` moves it; `--name` names a store
  explicitly. A store can no longer land in a tracked tree by default.
- **`semlith adopt <dir>`** moves an existing store into the home and registers
  it — a rename where it can be, a verified copy where it cannot, and no
  re-embedding either way. `--root` re-points a registered store whose corpus
  moved.
- **`semlith start`**: takes every registered store's write lock, runs the
  watcher over their roots, and serves a portal on `127.0.0.1:7365`. `--port`
  and `SEMLITH_PORT` change the port; nothing changes the address. If the port
  is taken it exits saying so rather than picking another, because the URL is
  meant to be a bookmark.
- **The portal**, compiled into the binary: a first-run welcome screen, and
  Stores, Files, Search, Index, Agents, Privacy and About. It shows each store's
  counts and the watcher's live event feed, the indexed files with the CLI's
  `path`/`ext`/`lang` filters and the reader that parsed each one, the same
  fused search the CLI and the MCP tools run, a folder picker whose index run
  streams progress as it happens, the client stanza for every documented agent,
  and a Privacy page with a packet-capture recipe.
- **`semlith mcp` forwards to a running daemon.** An agent's `semlith_index`
  used to be refused for as long as a watcher held the store; now the daemon is
  the writer and the agent is a client of it. Client configuration does not
  change, and with no daemon running `semlith mcp` behaves exactly as 0.8.0 did.
- **`--airgap`**, and `SEMLITH_AIRGAP=1`, on `index` and `start`: refuse to
  download model weights and exit naming the cache path, so a machine that
  pre-seeded `SEMLITH_MODEL_CACHE` can prove nothing was fetched.
- **A token rotate route**, behind the Privacy page's button: the old token is
  refused from the next request.

### Changed

- **Client stanzas lost their paths.** Every README stanza is now `semlith mcp`
  with no arguments, because the server opens every registered store plus a
  `.semlith` beside the working directory. Index a second repository and the
  agent that is already configured can search it, with no file to edit.
  `--store` still works and still wins when given.
- `semlith mcp` with no flags opens every registered store rather than
  `./.semlith` alone.
- The out-of-scope note in `AGENTS.md` and `docs/architecture.md` now states the
  loopback rule instead of forbidding a server, per
  [#41](https://github.com/semlith/semlith/issues/41). A CLI command or MCP tool
  is not done until its portal view exists, and `tests/portal.rs` is the gate.
- `turbovec` 0.9.0 → 1.0.0: `search_with_allowlist` returns a `Result` instead
  of panicking on an id the index does not hold, which is the better contract
  for a shard that legitimately lacks an id its range covers.
- `fastembed` 6.0.1 → 6.0.3.
- Three further Dependabot updates that landed on `develop` while this release
  was in flight and are merged into it rather than shipped separately: a
  patch-updates group of two crates, `Swatinem/rust-cache` in both workflows,
  and `softprops/action-gh-release` 3.0.2 → 3.0.3. Both actions stay SHA-pinned
  with their trailing version comment.
- `chacha20` in the lockfile, which had been yanked upstream. It arrives through
  `pdf-extract` → `lopdf` → `rand` and nothing here calls it, but
  `cargo install --locked` would otherwise pull a yanked crate.

### Security

- The portal binds `127.0.0.1` only, with no flag to change it. Every request
  needs a per-run token carried in a `SameSite=Strict; HttpOnly` cookie — 401
  and an empty body without it. The `Host` header must be `localhost`,
  `127.0.0.1` or `::1`, or the request gets 400. Every response carries a
  `Content-Security-Policy` allowing only `'self'`, and no CORS header is
  emitted anywhere. Each of those is asserted by a test.

### Dependencies

- **No new crate.** The HTTP server, the HTTP client the proxy uses, and the
  portal are all written against `std`, so the dependency count is unchanged at
  14 direct dependencies plus one dev-dependency — the same list 0.8.0 shipped,
  with `turbovec` and `fastembed` bumped. The portal adds 149 KB of embedded
  assets — HTML, CSS, JavaScript and five IBM Plex latin faces under the SIL
  OFL 1.1 — against a 1 MiB budget a test enforces.

## [0.8.0] - 2026-07-30

The documents a corpus is actually made of. A notebook, a Word file, a slide
deck, a spreadsheet or an HTML page is now read as the text a person opening it
would see, rather than as its markup, its JSON, or not at all.

### Added

- **Nine more formats, behind the same extraction the PDF reader already sat
  behind.** No new command and no new flag: `semlith index` reads them because
  it walked past them.

  | Extension | What is taken from it | Markers |
  | --- | --- | --- |
  | `.ipynb` | Every cell in notebook order, source and outputs. Stream output and a result's `text/plain` are kept, truncated at 2000 characters each; images, widgets and other MIME types are dropped. | `# Cell 3 (code)`, `# Output:` |
  | `.html`, `.htm` | The page's text. Tags go, `<script>` and `<style>` contents go with them, character entities are decoded. | — |
  | `.docx` | Paragraphs in document order, one per line; a table row's cells tab-separated. | — |
  | `.pptx` | Each slide's text, slides in numeric order. Speaker notes are not included. | `# Slide 11` |
  | `.xlsx` | Each sheet in workbook order, a line per row, tab-separated cells, shared and inline strings resolved. | `## Sheet: Q3 Notes` |
  | `.odt`, `.odp`, `.ods` | The same, from OpenDocument's `content.xml`. | `# Slide 2 (Intro)`, `## Sheet: Q3 Notes` |

  A marker exists wherever a format has a division a line number cannot
  express, so an excerpt says which slide or which cell it came from.

  Extracted HTML keeps every newline the source had, including the ones inside
  the tags that were removed. That is what keeps a hit's `file:line` range
  pointing at the line of the file on disk where the sentence lives, rather than
  at a line number that only exists after extraction. A spreadsheet is indexed
  as its cached cell values; formulas are not evaluated.

- **A cap on what an archive may decompress to: 32 MiB of text.** Six of the
  nine formats are ZIP archives, and the existing 8 MiB file cap only bounds the
  compressed file on disk.

  *Why.* A few hundred kilobytes of zeros expand to gigabytes. Without a bound
  on what comes out, the size of a run's largest allocation would be chosen by
  whoever wrote the file rather than by semlith. 32 MiB is more text than any
  real document holds and small enough that reaching it is a decision.

- **`zip` 8.6.0** (MIT), with `default-features = false` and only
  `deflate-flate2` — the decompressor and nothing else, no compressors and no
  ciphers.

### Changed

- **HTML files and notebooks are indexed differently than before, not just
  additionally.** Under 0.7.0 an `.html` file was indexed as its raw markup and
  a notebook as its raw JSON; both are now indexed as their text.

  *Why.* A notebook chunk was mostly `"cell_type"`, `"outputs"` and escaped
  newlines, and an HTML chunk was mostly attributes and closing tags. What a
  person is searching for is the third line of the fourth cell, or the sentence
  in the paragraph — so that is what gets embedded.

  *What to do.* Nothing for files indexed from now on. But indexing is keyed on
  content hashes, so a file already in a store is not re-read while its contents
  are unchanged: an existing store keeps its old markup and JSON chunks for
  those files until they change or the store is rebuilt. To convert one file,
  `semlith forget <PATH>` — it drops the file's chunks and its recorded hash, so
  the next `index` run reads it afresh. It takes exactly one path and no globs,
  so for a corpus of them the shorter route is to delete the store directory and
  index again. Neither is urgent; a stale chunk is worse retrieval, not a
  broken store.

- **A document that cannot be read is a skipped file.** Corrupt, truncated,
  password-protected, or over a cap — it lands in the run's `skipped` total,
  exactly as an unreadable PDF has since 0.1.0, and the run still exits 0 with
  every other file indexed. A panic inside an extractor is caught and becomes a
  skipped file too: these readers sit downstream of a decompressor and a
  document somebody else wrote, and one bad file should not end a run that is
  minutes from finishing.

- **No store format change and no migration.** `format_version` is untouched, a
  0.8.0 store is readable by 0.7.0 and a 0.7.0 store by 0.8.0, and downgrading
  loses the new formats and nothing else.

## [0.7.0] - 2026-07-30

A corpus larger than a repository. The first index of one says where it has got
to, survives being interrupted, and searching it costs a bounded amount of
memory rather than an amount that grows with the corpus.

### Changed

- **Breaking: a store created by 0.7.0 has a new layout, and an older semlith
  will not read it.** Vectors now live in a directory of fixed-size shards under
  `index/` instead of a single `index.tv`, recorded as `format_version` 2.

  *Why.* Everything else in this release follows from it. A search can hold a
  few shards instead of the whole corpus; a change to one file rewrites one
  shard instead of the entire index, which is what `semlith watch` does on every
  save; and an index run can make its work durable as it goes, because a
  checkpoint is a shard that has landed. None of the three is possible while the
  vectors are one file that must be written whole.

  *What to do.* Nothing, for a store you already have: 0.7.0 reads, searches and
  indexes into every store written before it exactly as 0.6.0 did, leaves it on
  its single `index.tv`, and does not touch its `format_version`. Only stores
  created by 0.7.0 are sharded. To move an existing store onto the new layout,
  delete the store directory and index it again — the vectors in an `index.tv`
  are quantized and cannot be split back out, so there is no migration that
  would not re-embed the corpus anyway. For a large corpus that costs hours;
  there is no hurry, and nothing breaks if you never do it.

  *If you downgrade.* A 0.6.0 binary meeting a 0.7.0 store refuses it, naming
  both format numbers. A 0.5.0 binary is older than `format_version` and has
  nothing to check, so it reads such a store as an empty corpus — if you keep a
  0.5.0 binary around, do not point it at a store 0.7.0 created.

### Added

- **A resident-memory budget for the vector index.** `SEMLITH_INDEX_MEMORY`, in
  megabytes, defaults to 512. A sharded store holds at most as many shards as
  that allows, putting down the coldest one to make room, and says on stderr
  when it has had to. `semlith stats` reports the shard count and the budget, so
  what a store costs to search is legible before searching it.

- **Checkpointed indexing.** A sharded store makes its vectors durable every
  thirty seconds and only then records the files they cover as indexed — in that
  order, because a hash written ahead of its vectors is a file the next run
  believes it has. An index run killed partway keeps everything committed so
  far, answers searches from it immediately, and the next run walks past it
  rather than starting again. Under 0.6.0 the same interruption left nothing.

- **Progress that predicts.** `semlith index` now says how many files of how
  many it has walked, the chunks per second it is managing, and an estimate of
  what is left. A run that resumes says how many files it skipped as already
  indexed.

- **Opening a store loads no vectors.** `stats`, `files` and `forget` read the
  index only if they must, and an MCP server holding several stores open for an
  agent costs nothing for them until something is searched.

### Performance

- Changing one file in a sharded store rewrites one shard rather than the whole
  index — the difference between watching a monorepo and not being able to.
- Search latency is unchanged for a store that fits inside its budget. A store
  larger than its budget pays to read shards back on each query; that cost is
  measured and reported rather than smoothed over.

## [0.6.0] - 2026-07-30

semlith works from whichever agent you already use, the MCP tools cover the
store rather than a fifth of it, and what counts as stable is written down.

### Fixed

- **The server no longer claims protocol revisions it cannot speak.**
  `initialize` answered with whatever `protocolVersion` the client asked for, so
  a client on `2026-07-28` was told semlith spoke `2026-07-28` — a revision that
  had removed the very handshake it was answering. semlith now holds a list of
  the revisions it implements and answers with the requested one when it is on
  that list, or with the newest one it does implement when it is not.

### Added

- **MCP `2026-07-28`, the stateless revision, alongside the handshake.** That
  revision deleted `initialize`, made `server/discover` mandatory and moved the
  protocol version onto every request. semlith serves both eras, deciding per
  message rather than per connection: a request carrying
  `_meta.io.modelcontextprotocol/protocolVersion` gets `resultType`, server
  identity in `_meta`, and `ttlMs`/`cacheScope` on `tools/list`; anything else
  gets exactly the answer 0.5.0 sent. A revision semlith does not implement
  comes back as `-32022` naming the ones it does.

  The advertised list is `2026-07-28`, `2025-11-25`, `2025-06-18`,
  `2024-11-05`, and every entry has a recorded session in `tests/mcp.rs`
  proving it. `2025-03-26` is deliberately absent: it is the only revision that
  required JSON-RPC batching.

- **Three more tools, so the MCP surface covers what the CLI does.**

  | Tool | What it does |
  | --- | --- |
  | `semlith_files` | Which files are indexed, narrowed by the same `path`/`ext`/`lang`/`store`, capped and saying how many it left out. |
  | `semlith_index` | Index a path into an open store, so a corpus becomes searchable mid-conversation. |
  | `semlith_forget` | Drop one file from a store. The file on disk is untouched. |

  `semlith_files` exists because an agent that cannot ask "is this indexed"
  reads an empty search result as "the corpus does not discuss this".

  Both writers take the store's lock for the call and give it back, so a store
  a `semlith watch` is holding comes back as a tool error naming the holder
  rather than as a corrupted index. With more than one store open they require
  a `store` argument: a store takes one writer, and there is no "the" store to
  guess at.

  `semlith_index` works to a wall-clock budget — 45 seconds, under the
  60-second tool timeout clients default to — then returns what it reached and
  how much is left. Calling it again continues rather than restarting, because
  indexing has been keyed on content hashes since 0.1.0. It never creates a
  store, so no tool call can contain a model download.

- **A setup stanza for every MCP client in common use**, each verified against
  that client's own documentation: Claude Code, Claude Desktop, Codex, GitHub
  Copilot in VS Code, Copilot CLI, Cursor, Windsurf, Zed, Gemini CLI,
  JetBrains, Cline and Goose. `tests/clients.rs` extracts every stanza from the
  README, parses it, and runs its command line against a real server, so a flag
  renamed in the code and not in the README fails the build rather than
  somebody's first attempt.

- **[`docs/compatibility.md`](docs/compatibility.md)** — which surfaces are a
  contract (CLI commands and flags, MCP tool names and schemas, the advertised
  protocol revisions, the store on disk, the `lib.rs` API) and which are free to
  change (ranking scores, human-readable output, stderr, the default model,
  additive JSON fields). It is explicit that 0.x is what backs the promise.

- **`format_version` in the store's meta table.** A store created by 0.6.0
  records format 1; a store written before the key existed is read as format 1
  and never rewritten; a store from a format the binary does not know is refused
  naming both numbers instead of misread. Written down now, while nothing has
  changed, so the first change that does happen fails loudly.

- **`SEMLITH_MCP_INDEX_BUDGET`**, in seconds, for a client whose tool timeout is
  not the usual one.

- **The MCP server says what it is on stderr** — the stores it opened, and the
  revision it negotiated when that differs from what was asked. stdout is the
  protocol; stderr is the only channel a stdio client captures, and "the agent
  sees no tools" was otherwise undiagnosable.

### Changed

- **`semlith forget` takes the store's write lock.** It rewrites `index.tv`
  exactly as indexing does, so it is a writer and now waits its turn like one.
  A `forget` that ran while `semlith watch` was saving could leave the index and
  the database disagreeing about which chunks exist. It now exits non-zero
  naming the holder instead.

### Performance

Measured on an Apple M1:

- The tool list grew from 2220 bytes for two tools to 4790 for five — roughly
  555 estimated tokens to 1197, measured through both release binaries. It is
  loaded into an agent's context once per session whether or not a tool is
  called, so three more tools cost about 640 tokens a session.
- An MCP server at rest holds no store lock: `semlith index` in another terminal
  against the store an open server is serving succeeds.

## [0.5.0] - 2026-07-30

One query across several stores, so an agent working across repositories asks
one question instead of one per repository.

### Added

- **`--store` is repeatable on the read commands.** `search`, `stats`, `files`
  and `mcp` cover every store named:

  ```sh
  semlith search "how is the store lock taken" -s ../api/.semlith -s ../cli/.semlith
  ```

  ```
  1. 0.033  [api] src/lock.rs:14-31
  2. 0.032  [cli] src/main.rs:96-104
  2 hits in 4.1ms across 2 stores: api 1, cli 1
  ```

  `-k` stays global — ten results over three stores is ten results. Filters
  apply to every store, and a filter matching files in only one of them returns
  that one's hits rather than reporting that nothing matched. Stores whose
  embedding models differ can be searched together: each embeds the query with
  its own model, and nothing downstream compares two models' numbers.

- **Every hit says which store it came from**, in the text output, in `--json`
  as a `store` field, and over MCP. A store is named after the directory holding
  it, so `../api/.semlith` is `api`; two stores that would collide get their
  paths instead.

- **`SEMLITH_STORE` accepts a list**, split the way `PATH` is, so an MCP server
  definition can name several stores without a wrapper script.

- **One MCP server, several stores.** `semlith_search` gained an optional
  `store` array that narrows a query, the tool description lists the stores that
  are open, an unknown name comes back as a tool error naming the real ones, and
  `semlith_stats` reports one line per store.

  Adding a store is cheap: measured on three 300-file stores sharing a model,
  one query embed per search rather than one per store, a median 3.4ms for one
  store against 4.0ms for three, and a server holding 137 MB whether it was
  opened on one store or on three — one loaded model, not three.

### Changed

- **A read command refuses a store path that is not already a store**, instead
  of creating one. `search`, `stats`, `files` and `mcp` exit non-zero naming the
  path. Previously a mistyped `--store` became an empty store that answered
  every question with nothing — invisible in a multi-store query, where the
  other stores still return hits. `index` still creates the store it is given.
- **`index`, `watch` and `forget` take exactly one `--store`** and exit non-zero
  if given more. They write, and a store has one writer.

### Notes

No schema change and no index format change: a 0.4.0 store is searched by 0.5.0
with no re-index, and a store written by 0.5.0 is read by the 0.4.0 binary. A
single-store invocation prints and serializes exactly what 0.4.0 did — the store
label is absent when there is nothing to tell apart.

## [0.4.0] - 2026-07-29

Keeps a store current while you work: files are re-embedded as they are saved,
and an agent already connected over MCP sees the change without restarting.

### Added

- **`semlith watch [PATHS...]`.** Stays running and re-embeds files as they are
  saved, so `semlith index` stops being something you have to remember.

  ```sh
  semlith watch ~/notes ./src
  ```

  It begins with the same incremental pass `index` runs — so whatever changed
  while nothing was watching is caught up — and then waits on filesystem events
  rather than polling. Measured on a 1000-file corpus: no measurable CPU over a
  60-second idle window, and about a second from a save to that text being
  searchable.

  New files are indexed, deleted files lose their chunks and vectors, and a
  rename moves the file rather than duplicating it. An editor that saves by
  writing a temp file and renaming it over the original is treated as an edit,
  not as a deletion followed by a new file. Ignore rules come from the same walk
  `index` uses, so `.gitignore`, hidden files and the store's own directory are
  skipped by construction rather than by a second set of rules.

  Events are batched until things go quiet for `--debounce` milliseconds (500 by
  default), so one save — or a formatter rewriting a file three times — costs one
  re-embed and one index write.

- **A long-running reader now sees another process's writes.** The store counts
  index rewrites, and a search reloads the vector index when that count has
  moved. In practice: run `semlith watch` beside your agent's `semlith mcp`
  server, and the agent's answers track your working tree with nothing
  restarted. The check is one SQLite read per search.

- **Ctrl-C stops a watcher cleanly.** `SIGINT` and `SIGTERM` end it at a batch
  boundary, so `index.tv` is written whole or not at all and no temp index is
  left behind. A second signal kills it outright. Unix only; on Windows the
  default terminate-immediately behaviour applies.

### Changed

- `semlith watch` holds the store's write lock for as long as it runs. A store
  has one writer, so `semlith index` against a watched store exits non-zero and
  names the watcher's process. Searching is unaffected.
- An indexing pass that changes nothing no longer rewrites `index.tv`.

### Compatibility

No schema change and no index format change. A 0.3.0 store is watched without
re-indexing, and a store written by 0.4.0 opens, searches and indexes under
0.3.0 — both verified against the 0.3.0 release binary. The only addition to the
store is one row in the existing `meta` table.

## [0.3.0] - 2026-07-29

Narrows a search to part of a corpus, so one store per repository can answer a
question about one subsystem.

### Added

- **`--path`, `--ext` and `--lang` on `semlith search`.** Each is repeatable.
  Repeats union, kinds intersect: `--ext rs --ext toml` is "Rust or TOML",
  `--path 'src/**' --ext md` is "Markdown, under `src`".

  ```sh
  semlith search "how does retry backoff work" --path 'src/http/**'
  semlith search "how does retry backoff work" --lang rust
  ```

  The filter is applied *before* either half of the search picks its results.
  Asking for eight hits inside a subdirectory returns the eight best hits in
  that subdirectory, not whatever survives filtering the eight best hits in the
  repository — which for a small subdirectory is usually nothing. Concretely:
  the vector index is scanned under a turbovec allowlist and the FTS5 query
  carries the same path predicate, both derived from one id-selection query, so
  rank fusion never sees a chunk one half was forbidden to return.

  Path patterns are SQLite `GLOB`. A pattern that does not start with `/` is
  anchored as `*/<pattern>` against the stored absolute path, so `src/**`
  works from any working directory; an absolute pattern means exactly itself.
  `*` crosses `/`, so `src/*` already reaches the whole subtree. Matching
  ignores case, so `--ext md` finds `README.MD`.

  A filter that selects no indexed file reports that, rather than reporting
  that the corpus does not match the query.

- **The `semlith_search` MCP tool takes the same filters**, as optional `path`,
  `ext` and `lang` arrays, which is the point of the release: an agent working
  on one subsystem can scope its question to that subsystem.

- **`semlith languages`** prints the language names `--lang` accepts and the
  extensions each covers. An unrecognised name is an error naming this command,
  not a silent empty result.

### Notes

No store format change. `files.path` has been recorded since 0.1.0, so
filtering works on an existing store with no re-indexing, and a store written
by 0.3.0 is readable by 0.2.0.

## [0.2.0] - 2026-07-29

Removes three of the four limitations 0.1.0 shipped with, cuts peak indexing
memory to a third, and changes the default embedding model.

### Changed

- **New default embedding model: `granite-embedding-small-english-r2`, int8.**
  Replaces `BGESmallENV15` for newly created stores. On a 6260-chunk benchmark
  of mixed Rust, Markdown and TypeScript it scored 16.00 code MRR@10 against
  BGE-small's 14.84, in a 52 MB download instead of 133 MB, at the same query
  latency. It is 384-dimensional, so the index geometry is unchanged.

  **Existing stores are not affected and are not migrated.** A store keeps the
  model it was built with, because vectors from two models are not comparable.
  To move an existing store onto the new default, delete the store directory
  and re-index.

- **Search is now hybrid.** Every query consults SQLite FTS5 for literal terms
  alongside the vector index, and the two rankings are fused by reciprocal rank.
  There is no flag: dense-only search cannot reliably find an exact identifier,
  which is one of the most common things asked of a code corpus. Existing
  stores have their keyword index built on first open, which costs no
  re-embedding.

  The `score` on a hit is now a fusion score rather than a cosine similarity.
  It orders results within one query and means nothing across queries.

- **ONNX Runtime thread count is chosen rather than defaulted.** On Apple
  silicon it is the performance-core count; elsewhere the full core count.
  ONNX Runtime synchronises threads per operator, so one thread on an
  efficiency core paces the whole batch — measured 16.5 chunks/sec at four
  threads against 13.9 at eight on a 4P+4E M1. Override with
  `SEMLITH_EMBED_THREADS`.

- **Minimum supported Rust version is now 1.89**, for `std::fs::File::try_lock`.

### Added

- **One writer per store.** An index run holds an OS advisory lock on the store
  for its duration. A second run exits non-zero naming the process that holds
  it, instead of interleaving writes until the vector index and the database
  disagree. The kernel releases the lock if the process dies, so an interrupted
  run leaves nothing to clean up and no stale file to delete by hand.

- `semlith models` lists the new default alongside fastembed's built-in models.

### Fixed

- A release whose git tag disagrees with `Cargo.toml` now fails the release
  build instead of publishing binaries labelled with a version they were not
  built from.

### Performance

Measured on a 4P+4E Apple Silicon laptop with 8 GB of RAM, over corpora of
mixed Rust, Markdown and TypeScript.

| store | warm query, p50 | indexing | peak RSS |
|---|---|---|---|
| 1.2k chunks | 2.7 ms | 27.6 chunks/sec | 600 MB |
| 9.9k chunks | 5.4 ms | 24.3 chunks/sec | 637 MB |
| 105k chunks | 22.7 ms | 23.5 chunks/sec | 595 MB |

- **Peak indexing memory is now roughly 600 MB and no longer grows with the
  corpus**, against ~1.7 GB in 0.1.0. Across a 1.2k, 9.9k and 105k chunk corpus
  it varies by 7 percent, and the largest corpus uses the least. Two causes:
  embedding batches were being flushed once per file rather than once per
  batch, so a single large file could hold thousands of chunks in memory; and
  the batch size itself was three times larger than it needed to be.
- **Indexing throughput is up from ~13 to ~23 chunks/sec**, from sizing the
  ONNX Runtime thread pool to the machine's performance cores.
- **Retrieval quality**, measured end to end through the binary over a
  6527-chunk corpus with 1809 self-labelled queries:

  | | code MRR@10 | docs MRR@10 |
  |---|---|---|
  | 0.1.0 (BGE-small, dense only) | 14.84 | 15.09 |
  | 0.2.0 (granite int8, dense only) | 16.00 | 14.08 |
  | **0.2.0 as shipped (granite int8 + FTS5)** | **17.90** | **15.62** |

  The model change alone would have regressed prose retrieval. Keyword fusion
  more than recovers it, which is why the two ship together.

### Library API

`semlith` is a published crate, so these are breaking changes to its Rust API.
The library API is unstable before 1.0 and changes with the minor version.

- `DEFAULT_MODEL: EmbeddingModel` is replaced by `default_model() -> Model`.
- `Semlith::open` takes `Option<Model>` rather than `Option<EmbeddingModel>`,
  and `Semlith::model` returns `&Model`. `Model` is an enum over fastembed's
  built-ins and the new default, which is not one of them.
- New modules: `embed` (model identity and loading) and `lock` (store locking).


## [0.1.0] - 2026-07-26

First release.

### Added

- **Local semantic search over files.** `semlith index` walks paths, extracts
  text, chunks it, embeds it locally, and stores the result. `semlith search`
  returns the best-matching excerpts with their file path and line range.
- **turbovec-backed vector index.** Vectors are quantized to 4 bits per
  coordinate and searched with SIMD. No training step, no rebuild as the corpus
  grows.
- **SQLite for everything else.** Chunk text, file paths, line spans and content
  hashes live in `store.db`; the vector index holds only vectors keyed by chunk
  id.
- **Incremental indexing.** Files are content-hashed with BLAKE3, so re-running
  `index` only re-embeds what changed and prunes what disappeared from disk. A
  file's hash is committed only after the vector index is durable, so an
  interrupted run re-indexes rather than leaving chunks that can never match.
- **MCP server.** `semlith mcp` speaks JSON-RPC over stdio and exposes
  `semlith_search` and `semlith_stats`, so any MCP-capable agent can query the
  store as a tool. The embedding model is loaded at startup so the first call is
  as fast as the rest.
- **PDF support.** PDFs are extracted to text automatically. Parser panics are
  caught so one malformed file cannot abort an indexing run.
- **Sensible skipping.** Honours `.gitignore` (including outside git repos),
  skips hidden files, binaries, and files over 8 MiB.
- **Commands** for inspecting and maintaining a store: `stats`, `files`,
  `forget`, `models`.
- **Model selection.** `--model` picks the embedding model when a store is
  created; the choice is then pinned, since vectors from two models are not
  comparable.

### Performance

Measured on an 8-core Apple Silicon laptop with 8 GB of RAM over 79 Rust source
files (1.5 MB, 2375 chunks):

- Warm query: ~6 ms
- Cold CLI start: ~250 ms, almost all of it loading the ONNX model
- Indexing: ~13 chunks/sec, ~1.7 GB peak RSS
- Re-index with nothing changed: 17 ms

[Unreleased]: https://github.com/semlith/semlith/compare/v0.49.0...HEAD
[0.49.0]: https://github.com/semlith/semlith/compare/v0.48.0...v0.49.0
[0.48.0]: https://github.com/semlith/semlith/compare/v0.47.1...v0.48.0
[0.47.1]: https://github.com/semlith/semlith/compare/v0.47.0...v0.47.1
[0.47.0]: https://github.com/semlith/semlith/compare/v0.46.4...v0.47.0
[0.46.4]: https://github.com/semlith/semlith/compare/v0.46.3...v0.46.4
[0.46.3]: https://github.com/semlith/semlith/compare/v0.46.2...v0.46.3
[0.46.2]: https://github.com/semlith/semlith/compare/v0.46.1...v0.46.2
[0.46.1]: https://github.com/semlith/semlith/compare/v0.46.0...v0.46.1
[0.46.0]: https://github.com/semlith/semlith/compare/v0.45.1...v0.46.0
[0.45.1]: https://github.com/semlith/semlith/compare/v0.45.0...v0.45.1
[0.45.0]: https://github.com/semlith/semlith/compare/v0.44.1...v0.45.0
[0.44.1]: https://github.com/semlith/semlith/compare/v0.44.0...v0.44.1
[0.44.0]: https://github.com/semlith/semlith/compare/v0.43.0...v0.44.0
[0.43.0]: https://github.com/semlith/semlith/compare/v0.42.0...v0.43.0
[0.42.0]: https://github.com/semlith/semlith/compare/v0.41.0...v0.42.0
[0.41.0]: https://github.com/semlith/semlith/compare/v0.40.0...v0.41.0
[0.40.0]: https://github.com/semlith/semlith/compare/v0.39.0...v0.40.0
[0.39.0]: https://github.com/semlith/semlith/compare/v0.38.0...v0.39.0
[0.38.0]: https://github.com/semlith/semlith/compare/v0.37.0...v0.38.0
[0.37.0]: https://github.com/semlith/semlith/compare/v0.36.0...v0.37.0
[0.36.0]: https://github.com/semlith/semlith/compare/v0.35.0...v0.36.0
[0.35.0]: https://github.com/semlith/semlith/compare/v0.34.0...v0.35.0
[0.34.0]: https://github.com/semlith/semlith/compare/v0.33.1...v0.34.0
[0.33.1]: https://github.com/semlith/semlith/compare/v0.33.0...v0.33.1
[0.33.0]: https://github.com/semlith/semlith/compare/v0.32.0...v0.33.0
[0.32.0]: https://github.com/semlith/semlith/compare/v0.31.0...v0.32.0
[0.31.0]: https://github.com/semlith/semlith/compare/v0.30.1...v0.31.0
[0.30.1]: https://github.com/semlith/semlith/compare/v0.30.0...v0.30.1
[0.30.0]: https://github.com/semlith/semlith/compare/v0.29.0...v0.30.0
[0.29.0]: https://github.com/semlith/semlith/compare/v0.28.0...v0.29.0
[0.28.0]: https://github.com/semlith/semlith/compare/v0.27.0...v0.28.0
[0.27.0]: https://github.com/semlith/semlith/compare/v0.26.1...v0.27.0
[0.26.1]: https://github.com/semlith/semlith/compare/v0.26.0...v0.26.1
[0.26.0]: https://github.com/semlith/semlith/compare/v0.25.0...v0.26.0
[0.25.0]: https://github.com/semlith/semlith/compare/v0.24.0...v0.25.0
[0.24.0]: https://github.com/semlith/semlith/compare/v0.23.0...v0.24.0
[0.23.0]: https://github.com/semlith/semlith/compare/v0.22.0...v0.23.0
[0.22.0]: https://github.com/semlith/semlith/compare/v0.21.0...v0.22.0
[0.21.0]: https://github.com/semlith/semlith/compare/v0.20.2...v0.21.0
[0.20.2]: https://github.com/semlith/semlith/compare/v0.20.1...v0.20.2
[0.20.1]: https://github.com/semlith/semlith/compare/v0.20.0...v0.20.1
[0.20.0]: https://github.com/semlith/semlith/compare/v0.19.0...v0.20.0
[0.19.0]: https://github.com/semlith/semlith/compare/v0.18.0...v0.19.0
[0.18.0]: https://github.com/semlith/semlith/compare/v0.17.3...v0.18.0
[0.17.3]: https://github.com/semlith/semlith/compare/v0.17.2...v0.17.3
[0.17.2]: https://github.com/semlith/semlith/compare/v0.17.1...v0.17.2
[0.17.1]: https://github.com/semlith/semlith/compare/v0.17.0...v0.17.1
[0.17.0]: https://github.com/semlith/semlith/compare/v0.16.0...v0.17.0
[0.16.0]: https://github.com/semlith/semlith/compare/v0.15.0...v0.16.0
[0.15.0]: https://github.com/semlith/semlith/compare/v0.14.0...v0.15.0
[0.14.0]: https://github.com/semlith/semlith/compare/v0.13.0...v0.14.0
[0.13.0]: https://github.com/semlith/semlith/compare/v0.12.0...v0.13.0
[0.12.0]: https://github.com/semlith/semlith/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/semlith/semlith/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/semlith/semlith/releases/tag/v0.10.0
[0.9.0]: https://github.com/semlith/semlith/releases/tag/v0.9.0
[0.8.0]: https://github.com/semlith/semlith/releases/tag/v0.8.0
[0.7.0]: https://github.com/semlith/semlith/releases/tag/v0.7.0
[0.6.0]: https://github.com/semlith/semlith/releases/tag/v0.6.0
[0.5.0]: https://github.com/semlith/semlith/releases/tag/v0.5.0
[0.4.0]: https://github.com/semlith/semlith/releases/tag/v0.4.0
[0.3.0]: https://github.com/semlith/semlith/releases/tag/v0.3.0
[0.2.0]: https://github.com/semlith/semlith/releases/tag/v0.2.0
[0.1.0]: https://github.com/semlith/semlith/releases/tag/v0.1.0
