---
theme: default
title: "Harness Engineering: Warum Rust die perfekte Sprache für agentische Entwicklung ist"
info: betterCode() Rust 2026 · Rainer Stropek, software architects
author: Rainer Stropek
colorSchema: light
lineNumbers: false
transition: fade
fonts:
  sans: Open Sans
  mono: JetBrains Mono
  weights: "200,400,600,800"
layout: cover
---

# Harness Engineering

## Warum Rust die perfekte Sprache für agentische Entwicklung ist

<br>

Rainer Stropek · software architects

betterCode() Rust 2026 · 26. November 2026

<!--
Begrüßung. Ich bin Rainer, ich baue seit Jahren Software mit und für Teams – und seit einiger Zeit zusammen mit Coding-Agenten.
-->

---
layout: statement
class: motto
---

# Deterministic Tools Rulez

<!--
Der Leitsatz für die nächsten 45 Minuten. Grammatikalisch daneben, dafür merkt man ihn sich.
Alles, was folgt – Typen, Lints, Architekturregeln, Tests, Hooks, CI – ist eine Variation davon.
-->

---

# Agenten in echten Projekten

<v-clicks>

- Agenten schreiben **schnell** plausiblen Code
- … und scheitern an dem, was **nicht im Prompt steht**
  - Build-Fehler, Toolchain-Details, Architekturregeln, Team-Konventionen
- Die übliche Reaktion: **<span>AGENTS</span>.md wächst**
  - „Verwende kein `unwrap`.“ „Fachlogik darf Axum nicht kennen.“ „Fehler immer als Problem Details.“
- Prosa ist eine **Bitte**, kein **Vertrag**
  - wird überlesen, vergessen, im Kontext verdrängt

</v-clicks>

---
layout: statement
---

# Eine Coding-Guideline, die sich per Code prüfen lässt, aber in <span>AGENTS</span>.md steht, ist ein Bug.

<!--
Kernthese des Vortrags. Alles Weitere ist die Umsetzung dieses Satzes.
-->

---

# Harness Engineering

Den Agenten mit **Werkzeugen**, **Feedback-Schleifen** und **Leitplanken** in den Entwicklungsprozess einbetten.

<div class="grid grid-cols-2 gap-8 mt-6">
<div>

### Was ein Agent braucht

<v-clicks>

- Schnelles Feedback
- Präzise Fehler: **was** und **wie**
- Einen Befehl, der „fertig“ definiert
- Regeln, die er nicht umgehen kann

</v-clicks>

</div>
<div>

### Was Rust mitbringt

<v-clicks>

- Typsystem: ganze Fehlerklassen sind **nicht darstellbar**
- Compiler- und Clippy-Meldungen mit Vorschlägen
- Maschinenlesbar: `--message-format=json`
- Eine Toolchain: `cargo` für Build, Test, Lint, Abhängigkeiten

</v-clicks>

</div>
</div>

---

# Die Leiter: von Prosa zu Determinismus

<div class="ladder mt-4">
  <div class="rung" v-click><span class="n">1</span><b>Typen</b>Der Fehler lässt sich gar nicht schreiben</div>
  <div class="rung" v-click><span class="n">2</span><b>Clippy</b>Der Fehler wird sofort gemeldet und begründet.</div>
  <div class="rung" v-click><span class="n">3</span><b>Architektur</b>Crate-Grenzen und cargo-deny</div>
  <div class="rung" v-click><span class="n">4</span><b>Tests</b>Unit, Property, End-to-End</div>
  <div class="rung" v-click><span class="n">5</span><b>just check</b>Ein Befehl für alles</div>
  <div class="rung" v-click><span class="n">6</span><b>Stop-Hook</b>Der Agent kommt nicht dran vorbei</div>
  <div class="rung" v-click><span class="n">7</span><b>CI + Review</b>Beweis für Menschen, Menschen für die Regeln</div>
</div>

<div class="note mt-4" v-click>Bewusst minimal: pro Konzept <b>eine</b> Einstellung und ein Link. Kein Template, sondern Pointer.</div>

---

# Die Beispiel-App

<div class="grid grid-cols-[3fr_2fr] gap-6">
<div>

```mermaid {scale: 0.85}
flowchart LR
  cli["cli<br/>(clap, reqwest)"] -. HTTP .-> api["api<br/>(Axum)"]
  cli --> contracts["contracts<br/>(DTOs, serde)"]
  api --> contracts
  api --> domain["domain<br/>(keine Abhängigkeiten)"]
```

</div>
<div class="text-sm">

- `domain`: ganzzahlige Division
- `api`: `POST /divide`, **RFC 9457**-Fehler
- `cli`: `divide 10 3`
- `contracts`: gemeinsamer JSON-Vertrag

<div class="note mt-4">
Durchgezogene Pfeile sind Cargo-Abhängigkeiten, HTTP ist nur Laufzeit.<br>
Der Crate-Graph <b>ist</b> die Architektur.
</div>

</div>
</div>

---

# Typen: Division durch null ist nicht darstellbar

```rust {*|1|2-4|1}{at:1}
pub fn divide(dividend: i32, divisor: NonZeroI32) -> Result<i32, DivideError> {
    dividend
        .checked_div(divisor.get())
        .ok_or(DivideError::Overflow)
}
```

<v-clicks>

- `NonZeroI32`: eine 0 kann **gar nicht übergeben** werden, der Compiler verhindert es
- Bleibt ein Fehlerfall: `i32::MIN / -1` passt nicht in `i32` → `checked_div` liefert `None`
- Bonus: `Div<NonZero<u32>>` gibt es in std nur für **vorzeichenlose** Typen, genau wegen dieses Überlaufs

</v-clicks>

<div class="links mt-6">

[std::num::NonZero](https://doc.rust-lang.org/std/num/struct.NonZero.html)

</div>

<!--
Agentenfehler werden zu Compilerfehlern statt zu Laufzeitfehlern – das ist die erste Sprosse.
-->

---

# An der Grenze: parsen, nicht validieren

<div class="grid grid-cols-[11fr_9fr] gap-4">
<div>

```rust {*|3,5-6|7-9|10-11|all}
async fn divide(
    State(calculator): State<Arc<dyn Calculator>>,
    payload: Result<Json<DivideRequest>, JsonRejection>,
) -> Result<Json<DivideResponse>, ApiError> {
    let Json(request) =
        payload.map_err(ApiError::InvalidRequest)?;
    // Ab hier garantiert der Typ „nicht null“
    let divisor = NonZeroI32::new(request.divisor)
        .ok_or(ApiError::DivisionByZero)?;
    let quotient =
        calculator.divide(request.dividend, divisor)?;
    Ok(Json(DivideResponse { quotient }))
}
```

</div>
<div class="wrap" v-click="2">

```http
HTTP/1.1 400 Bad Request
content-type: application/problem+json

{
  "type": "https://divide.example/problems/division-by-zero",
  "title": "Division by zero",
  "status": 400,
  "detail": "The divisor must not be 0."
}
```

<div class="note mt-2" v-click="4">Jeder Handler-Fehler, auch kaputtes JSON, wird zu <code>application/problem+json</code>.</div>

</div>
</div>

<div class="links mt-4">

[Parse, don't validate](https://lexi-lambda.github.io/blog/2019/11/05/parse-don-t-validate/)
[RFC 9457](https://www.rfc-editor.org/rfc/rfc9457)
[Axum: Fehlerbehandlung](https://docs.rs/axum/latest/axum/error_handling/index.html)

</div>

<!--
Bei kaputtem JSON behalten wir Axums Statuscode (400, 415 oder 422), nur das Format wird Problem Details.
-->

---
layout: section
class: demo
---

# Code

## Tour 1: Die Beispiel-App

`cargo run -p api` · `cargo run -q -p cli -- 10 0`

<!--
Tour 1. Kernaussagen: Bewusst minimal, kein Template. NonZeroI32 macht Division durch null undarstellbar; Parse, don't validate an der Grenze; jeder Handler-Fehler wird Problem Details. Stub über den Calculator-Trait. Demo: API starten, 10/3, 10/0, i32::MIN/-1.
-->

---
layout: section
---

# Clippy

## Regeln als Code statt als Prosa

---

# Workspace-Lints

```toml {*|1|2|3|4|all}
[workspace.lints.clippy]
unwrap_used = "deny"                     # no hidden panics
arithmetic_side_effects = "deny"         # overflow must be handled explicitly
allow_attributes_without_reason = "deny" # every exception needs a justification
```

```toml
# crates/*/Cargo.toml: jedes Crate muss mitmachen
[lints]
workspace = true
```

<v-clicks>

- Clippy hat über 800 Lints; die **Restriction**-Gruppe ist standardmäßig aus, man wählt gezielt
- In `Cargo.toml`, also versioniert, für Mensch, Agent und CI gleich
- `-D warnings` in `just lint`: eine Warnung ist ein Fehler

</v-clicks>

<div class="links mt-4">

[Alle Clippy-Lints](https://rust-lang.github.io/rust-clippy/master/)
[Cargo: lints-Abschnitt](https://doc.rust-lang.org/cargo/reference/manifest.html#the-lints-section)

</div>

<!--
Kernbotschaft: Die Guidelines stehen nicht in AGENTS.md, sondern in `Cargo.toml`, und der Compiler setzt sie durch.

[click] Zentral im Workspace-Manifest. Kein `#![deny]` in jeder `lib.rs`, keine Flags nur im CI-Skript.

[click] `unwrap` ist der Lieblings-Shortcut von Agenten: kompiliert schnell, stürzt zur Laufzeit ab. Jetzt: behandeln oder mit `?` weiterreichen. `expect("…")` bleibt erlaubt, dort steht, warum der Fall nicht eintritt.

[click] Brücke zu Slide 8: Agent schreibt `a / b`. Debug-Build: Panic beim Überlauf. Release: still falsches Ergebnis. Erzwingt `checked_*`, `wrapping_*` oder `saturating_*`, also eine bewusste Entscheidung.

[click] Der wichtigste der drei: schließt den Notausgang. Jede Ausnahme braucht `reason`. Vorschau auf die nächsten Slides und auf CODEOWNERS.

[click] Stolperfalle: Ohne `[lints] workspace = true` gilt für ein Crate keine Regel. Neues Crate vom Agenten, zwei Zeilen vergessen, alles aus. Deshalb stehen später alle `Cargo.toml` in CODEOWNERS.

[click] Restriction nicht komplett einschalten, manche Lints widersprechen sich. Gezielt auswählen.

[click] Mensch, Agent und CI prüfen gegen dieselben Regeln: Deterministic Tools Rulez.

[click] Agenten behandeln Warnungen als Rauschen, der Stop-Hook sieht nur den Exit-Code. Eine Warnung muss den Build brechen, sonst wirkt sie nicht.
-->

---

# Die Lint-Meldung ist ein Prompt

```toml
# clippy.toml
disallowed-methods = [
  { path = "std::thread::sleep", reason = "blocks the Tokio runtime thread", replacement = "tokio::time::sleep" },
]
```

```text {*|5|6}{at:2}
error: use of a disallowed method `std::thread::sleep`
  --> crates/cli/src/main.rs:22:5
   |
22 |     std::thread::sleep(std::time::Duration::from_millis(100));
   |     ^^^^^^^^^^^^^^^^^^ help: blocks the Tokio runtime thread: `tokio::time::sleep`
   = help: to override `-D warnings` add `#[allow(clippy::disallowed_methods)]`
```

<v-clicks>

- Team-Regeln per **Konfiguration** statt eigenem Lint: `disallowed-methods`, `disallowed-types`, `disallowed-macros`
- `reason` und `replacement` landen wörtlich beim Agenten, der sich damit selbst korrigiert
- Letzte Zeile: das Werkzeug bietet auch den **Notausgang** an → nächste Folie

</v-clicks>

<div class="links mt-4">

[Clippy-Konfiguration: alle Optionen](https://doc.rust-lang.org/clippy/lint_configuration.html)

</div>

---

# Ausnahmen nur mit Begründung

<div class="grid grid-cols-2 gap-6">
<div>

```rust
// ❌ wird abgelehnt
#[allow(clippy::arithmetic_side_effects)]
pub fn divide(/* … */) { /* … */ }
```

<v-click>

```text
error: `allow` attribute without specifying a reason
   = help: try adding a reason at the end
           with `, reason = ".."`
```

</v-click>

</div>
<div v-click>

```rust
// ✅ sichtbar im Diff, begründet,
//    und warnt, wenn sie überflüssig wird
#[expect(
    clippy::arithmetic_side_effects,
    reason = "MIN / -1 is handled above"
)]
```

</div>
</div>

<v-click>

<div class="note mt-6">
Agenten „lösen“ Lint-Fehler gerne mit <code>#[allow]</code>. Mit <code>allow_attributes_without_reason</code> wird jede Ausnahme begründet und im Review sichtbar.
</div>

</v-click>

---

# Und wenn Konfiguration nicht reicht?

Eigene Lints mit **Dylint**: als dynamische Bibliothek geladen, nutzt die Compiler-Interna wie Clippy

<v-clicks>

- Beispiel-Idee: „Jeder Axum-Handler liefert `Result<_, ApiError>`“
- Beispiel-Idee: „Jedes DTO hat `#[serde(deny_unknown_fields)]`“
- Preis: Nightly-Toolchain, Compiler-APIs ändern sich

</v-clicks>

<div class="note mt-6" v-click>
Reihenfolge: erst Lint aus der Liste aktivieren, dann <code>clippy.toml</code>, erst dann ein eigener Lint.
</div>

<div class="links mt-4">

[Dylint (Trail of Bits)](https://github.com/trailofbits/dylint)
[Clippy: Lints schreiben](https://doc.rust-lang.org/clippy/development/adding_lints.html)

</div>

---
layout: section
class: demo
---

# Code

## Tour 2: Clippy

`Ok(dividend / divisor.get())` · `just lint`

<!--
Tour 2. Kernaussagen: Eine prüfbare Guideline in AGENTS.md ist ein Bug. Die Lint-Meldung ist ein Prompt (reason, replacement). Ausnahmen nur mit reason. Demo: naive Division → arithmetic_side_effects; #[allow] ohne reason → abgelehnt; std::thread::sleep → disallowed-methods. Aufräumen mit git restore.
-->

---
layout: section
---

# Architektur

## Strukturregeln deterministisch prüfen

---

# Der Crate-Graph ist die Architektur

<div class="grid grid-cols-2 gap-6">
<div>

```toml
# crates/domain/Cargo.toml
# No runtime dependencies: the business logic
# knows nothing about HTTP, JSON or CLIs.
[dependencies]
```

```text {*|5-7}{at:4}
error[E0432]: unresolved import `axum`
 --> crates/domain/src/lib.rs:3:5
  |
3 | use axum::Router;
  = help: if you wanted to use a crate named `axum`,
          use `cargo add axum` to add it
          to your `Cargo.toml`
```

</div>
<div>

<v-clicks>

- Was nicht in `[dependencies]` steht, kann das Crate **nicht verwenden**
- Der Compiler setzt die Schichtung durch, ganz ohne Zusatzwerkzeug
- Eine Ebene feiner: Sichtbarkeit (`pub(crate)`) hält Interna aus der öffentlichen API

</v-clicks>

<div class="note mt-6" v-click>
Die Lücke: Der Compiler <b>schlägt selbst</b> <code>cargo add axum</code> vor und ist danach zufrieden.
</div>

</div>
</div>

---

# cargo-deny: wer darf wovon abhängen?

```toml
# deny.toml
[bans]
deny = [
  { crate = "axum", wrappers = ["api"], reason = "HTTP belongs in the api layer; domain and cli stay framework-free" },
]
```

```text
error[banned]: crate 'axum = 0.8.9' is explicitly banned
  ├ axum v0.8.9
    ├── api v0.1.0
    └── domain v0.1.0
```

<v-clicks>

- `wrappers`: nur `api` darf **direkt** von Axum abhängen
- Wir nutzen nur `bans`, cargo-deny prüft auch Lizenzen, Advisories und Quellen
- Gerade bei Agenten wertvoll: sie fügen gerne Crates hinzu

</v-clicks>

<div class="links mt-2">

[cargo-deny Buch](https://embarkstudios.github.io/cargo-deny/)
[bans: alle Optionen](https://embarkstudios.github.io/cargo-deny/checks/bans/cfg.html)
[cargo_metadata (ArchUnit-artige Tests)](https://docs.rs/cargo_metadata)

</div>

---
layout: section
class: demo
---

# Code

## Tour 3: Architektur

`cargo add -p domain axum` · `just arch`

<!--
Tour 3. Kernaussagen: Crate-Grenzen sind die stärkste Architekturregel und kosten nichts. Der Compiler schlägt selbst cargo add vor – cargo-deny schließt die Lücke. Ehrlich: nur die Axum-Regel ist per cargo-deny abgesichert. Aufräumen: git restore crates/domain/Cargo.toml Cargo.lock.
-->

---
layout: section
---

# Tests

## Unit, Property, End-to-End

---

# Was getestet wird und wie

<v-clicks>

| Ebene | Was | Wie |
|---|---|---|
| `domain` | Fachlogik | Unit-Tests + **Property-Test** |
| `api` | DTOs, Statuscodes, Problem Details | Unit-Tests mit **Stub** für die Fachlogik, `tower::ServiceExt::oneshot` |
| `cli` | Parameter-Parsing | `Args::try_parse_from`, ohne Netzwerk |
| End-to-End | CLI-Binary gegen API-Prozess | `#[ignore]` + `just e2e` |

</v-clicks>

<div class="note mt-6" v-click>
Agenten schreiben gerne Tests, die grün sind, aber wenig prüfen. Tests sind Leitplanken, also gehören sie mit ins Review (CODEOWNERS).
</div>

<div class="links mt-4">

[mockall (Mocks statt handgeschriebener Stubs)](https://docs.rs/mockall)
[cargo-mutants (prüft die Tests selbst)](https://mutants.rs/)

</div>

---

# Property-Tests: die Strategie entscheidet

```rust {*|*|1-7|12-13}{at:1}
fn dividends() -> impl Strategy<Value = i32> {
    prop_oneof![Just(i32::MIN), Just(i32::MAX), Just(0), any::<i32>()]
}

fn divisors() -> impl Strategy<Value = NonZeroI32> {
    prop_oneof![Just(nz(-1)), Just(nz(1)), any::<NonZeroI32>()]
}

proptest! {
    #[test]
    fn matches_wide_integer_division(dividend in dividends(), divisor in divisors()) {
        let wide = i64::from(dividend).checked_div(i64::from(divisor.get()));
        prop_assert_eq!(divide(dividend, divisor).ok(), wide.and_then(|q| i32::try_from(q).ok()));
    }
}
```

<v-clicks>

- Nur `any::<i32>()`: findet `i32::MIN / -1` **praktisch nie** (ca. 1 : 2⁶⁴ pro Fall)
- Mit Randwerten: `minimal failing input: dividend = -2147483648, divisor = -1`
- **Orakel**: dieselbe Rechnung in `i64`, wo sie nicht überlaufen kann

</v-clicks>

<div class="links">

[Proptest-Buch](https://proptest-rs.github.io/proptest/)

</div>

<!--
Strategie = wie proptest Eingaben erzeugt. `any::<i32>()` gleichverteilt, `Just(x)` immer x, `prop_oneof!` wählt pro Fall eine Variante (gleich gewichtet). `proptest!` macht daraus einen normalen `#[test]`, der 256-mal läuft.

[click] Nur `any::<i32>()`: `i32::MIN` (1 : 2³²) und `-1` (1 : 2³²) gleichzeitig, also ca. 1 : 2⁶⁴ pro Fall. 300.000 Fälle ausprobiert, kein Treffer.

[click] Mit Randwerten: `i32::MIN` in ca. 1/4 der Fälle, `-1` in ca. 1/3, zusammen ca. 1 : 12. Bei 256 Fällen praktisch immer gefunden. Bei Rot verkleinert proptest auf das minimale Gegenbeispiel und speichert es in `proptest-regressions/`. Präziser Fehlerbericht für den Agenten.

[click] Orakel: dieselbe Rechnung in `i64`, wo sie nicht überlaufen kann. Passt das Ergebnis in `i32`, ist es der Erwartungswert, sonst `None`. `divide(…).ok()` macht aus `Err` ebenfalls `None`. Eine Zeile prüft also beides: richtiges Ergebnis und Fehler genau dann, wenn es nicht passt.
-->

---
layout: section
class: demo
---

# Code

## Tour 4: Tests

`cargo test -p domain matches_wide` · `just e2e`

<!--
Tour 4. Kernaussagen: Proptest ist kein Zauber – die Strategie entscheidet, Randwerte beimischen. Orakel in i64. #[expect] mit reason schaltet Sprosse 2 billig ab – deshalb gibt es Sprosse 4. Aufräumen: git restore + rm -rf crates/domain/proptest-regressions.
-->

---
layout: section
---

# Ein Befehl für alles

## … und der Agent kommt nicht daran vorbei

---

# just: QA in einem Befehl

```just {*|2|5|7-9}{at:1}
# Fast QA: what the agent must keep green (Stop hook)
check: fmt lint arch test

# Full QA including end-to-end tests (CI)
ci: check e2e

# Clippy with the workspace lints; warnings fail the build
lint:
    cargo clippy --workspace --all-targets --quiet -- -D warnings
```

<v-clicks>

- **Ein** Befehl für Mensch, Agent und CI: `just check`
- Schnell genug für jede Agenten-Runde; E2E nur in `just ci`
- `--quiet` bei Clippy und Tests: der Agent liest jede Zeile, weniger Rauschen spart Kontext

</v-clicks>

<div class="links mt-4">

[Handbuch zu just](https://just.systems/man/en/)

</div>

---

# Stop-Hook: erst grün, dann fertig

<div class="grid grid-cols-[11fr_9fr] gap-4">
<div>

```json
// .claude/settings.json
{ "hooks": { "Stop": [{ "hooks": [{
  "type": "command",
  "command": "\"$CLAUDE_PROJECT_DIR\"/.claude/hooks/qa-gate.sh"
}] }] } }
```

</div>
<div>

```bash {*|2|4-8|all}{at:2}
cd "$CLAUDE_PROJECT_DIR"
cargo fmt --all # tools fix what tools can fix

if ! output=$(just check 2>&1); then
  echo "QA failed. Fix the problems below …" >&2
  echo "$output" | head -n 50 >&2
  exit 2 # block stopping; stderr goes to the agent
fi
```

</div>
</div>

<v-clicks>

- Läuft jedes Mal, wenn der Agent seine Runde beenden will
- Formatieren erledigt das Werkzeug, nicht der Agent; CI prüft mit `--check`
- Exit-Code `2`: das Beenden wird **blockiert**, der Agent bekommt die Fehlermeldungen
- Fehlt ein Werkzeug, ist das Harness kaputt, nicht der Code: Exit-Code `1`, Meldung an den Menschen, kein Block
- Endlosschleifen: Abbruch erst nach acht Blocks **ohne Tool-Aufruf**

</v-clicks>

<div class="links">

[Claude Code Hooks](https://code.claude.com/docs/en/hooks)

</div>

---

# <span>AGENTS</span>.md: vorher und nachher

<div class="grid grid-cols-2 gap-6">
<div v-click>

### Vorher

```markdown
- Never use unwrap().
- Handle integer overflow.
- Use tokio::time::sleep, not std::thread::sleep.
- The domain crate must not use axum.
- Every #[allow] needs a comment.
- Always run cargo fmt, clippy and the tests.
- …
```

</div>
<div v-click>

### Nachher

```markdown
- Before you finish: `just check` must be green.
  A Stop hook enforces this.
- Lint, architecture and test rules live in code
  (`Cargo.toml`, `clippy.toml`, `deny.toml`), not here.
  If a rule blocks you, fix the code. Do not weaken
  the rule; changes to those files need a human review.
```

</div>
</div>

<div class="note mt-6" v-click>
Intention in Prosa, Regeln in Code.
</div>

---
layout: section
class: demo
---

# Code + Live-Demo

## Tour 5: just und Stop-Hook

„Füge einen Endpunkt `/modulo` hinzu …“

<!--
Tour 5. Kernaussagen: Ein Befehl für Mensch, Agent und CI. Intention in Prosa, Regeln in Code. Der Stop-Hook formatiert selbst und blockiert mit Exit-Code 2, bis just check grün ist. Fallback ohne Agent: Code kaputt machen, CLAUDE_PROJECT_DIR=$PWD .claude/hooks/qa-gate.sh; echo $?

Live: Claude Code mit knappem Prompt. Erwartung: a % b oder fehlende Überlaufbehandlung (i32::MIN % -1 löst ebenfalls einen Panic aus). Stop-Hook blockiert, Agent korrigiert sich. Fallback-Aufzeichnung bereithalten.
-->

---
layout: section
---

# CI und Review

## Beweis für Menschen, Menschen für die Regeln

---

# CI: dasselbe Rezept, plus End-to-End

<div class="grid grid-cols-2 gap-6">
<div>

```toml
# rust-toolchain.toml
[toolchain]
channel = "1.99.1"
components = ["clippy", "rustfmt"]
```

```yaml
# .github/workflows/ci.yml (Auszug)
steps:
  - uses: actions/checkout@v7
  - uses: taiki-e/install-action@v2
    with:
      tool: just,cargo-deny
  - run: just ci
```

</div>
<div>

<v-clicks>

- **Gepinnte Toolchain**: neue Clippy-Versionen bringen neue Lints, ohne Pin ist „deterministisch“ gelogen
- rustup liest die Datei automatisch, auch auf dem Runner
- Kein eigenes CI-Skript: `just ci`
- Als **Required Status Check**: der Nachweis, dass QA lief, bevor etwas ausgeliefert wird

</v-clicks>

</div>
</div>

<div class="links mt-4">

[rustup: Toolchain-Datei](https://rust-lang.github.io/rustup/overrides.html#the-toolchain-file)
[GitHub Actions](https://docs.github.com/en/actions)
[Rulesets](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/about-rulesets)

</div>

---

# Wann muss ein Mensch draufschauen?

<div class="grid grid-cols-2 gap-6">
<div>

```text
# .github/CODEOWNERS
/clippy.toml          @rstropek
/deny.toml            @rstropek
/justfile             @rstropek
/rust-toolchain.toml  @rstropek
Cargo.toml            @rstropek
/Cargo.lock           @rstropek
/crates/*/tests/      @rstropek
/AGENTS.md            @rstropek
/.claude/             @rstropek
/.github/             @rstropek
```

</div>
<div>

<v-clicks>

- Der Agent darf Code ändern, aber nicht **unbemerkt die Leitplanken**
- Die Checkliste für Pflicht-Reviews **ist** diese Datei
- Ruleset „Require review from Code Owners“, Agent mit eigener Identität
- Im Code: `allow_attributes_without_reason` macht Ausnahmen sichtbar
- Lokal optional: `permissions.deny` in `.claude/settings.json`

</v-clicks>

</div>
</div>

<div class="links mt-4">

[CODEOWNERS](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-code-owners)
[dependency-review-action](https://github.com/actions/dependency-review-action)
[Claude Code: Permissions](https://code.claude.com/docs/en/permissions)

</div>

---
layout: section
class: demo
---

# Code

## Tour 6: CI und Review

<!--
Tour 6. Kernaussagen: Deterministisch heißt gleiche Toolchain-Version. CI ruft dasselbe Rezept (just ci) auf – Nachweis vor dem Ausliefern. CODEOWNERS ist die Checkliste für Pflicht-Reviews; alle Cargo.toml und Integrationstests sind abgedeckt. Voraussetzung: Agent pusht unter eigener Identität.
-->

---

# Zusammenfassung

<div class="ladder mt-2">
  <div class="rung"><span class="n">1</span><b>Typen</b><span><code>NonZeroI32</code>, parse don't validate</span></div>
  <div class="rung"><span class="n">2</span><b>Clippy</b><span><code>[workspace.lints]</code>, <code>clippy.toml</code> mit <code>reason</code>, <code>#[expect]</code></span></div>
  <div class="rung"><span class="n">3</span><b>Architektur</b><span>Crate-Graph, <code>cargo deny check bans</code></span></div>
  <div class="rung"><span class="n">4</span><b>Tests</b><span>Stub, Proptest mit Randwerten, E2E</span></div>
  <div class="rung"><span class="n">5</span><b>just check</b><span>ein Befehl, wenig Rauschen</span></div>
  <div class="rung"><span class="n">6</span><b>Stop-Hook</b><span>Exit-Code 2 bis grün</span></div>
  <div class="rung"><span class="n">7</span><b>CI + Review</b><span><code>just ci</code>, gepinnte Toolchain, CODEOWNERS</span></div>
</div>

<div class="note mt-4">
Rust liefert das Rohmaterial: präzises, schnelles, maschinenlesbares Feedback. Harness Engineering macht daraus einen Prozess.
</div>

---
layout: cover
---

# Danke!

Workshop am **2. Dezember 2026**: Agent-Ready Rust – Harness Engineering für AI Coding Agents

Code und Folien: dieses Repository · Rainer Stropek · software architects
