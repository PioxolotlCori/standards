# standards

Standardy nowej Cori: reguły kodu w Rust, szablon repozytorium i potok CI, bezpieczeństwo i zgodność (CRA, NIS2,
RODO), rejestr odstępstw od modelu docelowego. Repo jest prywatne, wszelkie prawa zastrzeżone.

## Stan

Krok K0, 18.12.2026. Standard przeszedł przez pierwszą usługę (bot Discorda, `PioxolotlCori/discord`) i leży tutaj;
zmienia się tylko przez PR. Szablon usługi w Rust sprawdza CI tego repo i repo próbne `PioxolotlCori/template-trial`.

## Zawartość

| Plik | Co w nim |
|---|---|
| [docs/](docs/README.md) | standard Rusta, bezpieczeństwo i zgodność, rejestr odstępstw, opis szablonu |
| [docs/documentation.md](docs/documentation.md) | standard dokumentacji usług, w tym obowiązkowe diagramy |
| [templates/rust-service/](templates/rust-service/) | szablon repozytorium usługi w Rust (kompilowalny crate) |
| [templates/new-service.sh](templates/new-service.sh) | zakłada nowe repo z szablonu: nazwa, prefiks scenariuszy, katalog |
| [AGENTS.md](AGENTS.md) | zasady dla agentów pracujących w tym repo |
| [.woodpecker.yaml](.woodpecker.yaml) | potok CI: markdown, sekrety, szablon (format, clippy, testy, `cargo-deny`) |
