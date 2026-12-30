# service-template

Jedno zdanie: czym jest usługa i komu służy. Repo prywatne, wszelkie prawa zastrzeżone.
Repo powstało z szablonu `templates/rust-service` w `PioxolotlCori/standards`.

| | |
|---|---|
| Specyfikacja | [openspec/specs/](openspec/specs/zycie-procesu/spec.md) (OpenSpec: wymagania `SVC-NNN`, scenariusze `SVC-NNN.n`, testy mają znacznik `spec: SVC-NNN.n`); proces zmian: maszynownia (`PioxolotlCori/maszynownia`, `.masz/config.toml`) |
| Wdrożenie | stack w `Pioxolotl/InfraAutomation` (do uzupełnienia) |
| Obraz | `ghcr.io/pioxolotlcori/service-template:main` (distroless, bez roota) |
| Manifest | [service.app.yaml](service.app.yaml) (część aplikacyjna, standard usług 2.3) |
| Dokumentacja | [docs/](docs/README.md); [CHANGELOG.md](CHANGELOG.md) |

## Polecenia

| Polecenie | Co robi |
|---|---|
| `cori-service-template` | uruchamia usługę (zmienne: `CORI_HEARTBEAT`, `CORI_HEARTBEAT_SECS`) |
| `cori-service-template health` | kod 0, gdy usługa biła sercem w ciągu pięciu odstępów (healthcheck kontenera) |

## Rozwój

Rust w WSL albo w kontenerze. Przed wypchnięciem te same kontrole co CI:

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo nextest run --locked --all-features --profile ci   # JUnit: target/nextest/ci/junit.xml
cargo test --locked --all-features --doc
masz check --base --junit target/nextest/ci/junit.xml     # maszynownia (uvx --from git+https://github.com/PioxolotlCori/maszynownia@<sha> masz)
cargo deny --locked check
podman run --rm -v "$PWD:/repo" -w /repo ghcr.io/gitleaks/gitleaks:v8.30.1 dir . --redact --no-banner
podman run --rm -v "$PWD:/w" -w /w docker.io/woodpeckerci/woodpecker-cli:v3.21.0 lint .woodpecker
podman run --rm -v "$PWD:/app" -w /app docker.io/orhunp/git-cliff --output CHANGELOG.md   # lista zmian z commitów
```

Potok CI w [.woodpecker/](.woodpecker/), cztery części: `ci.yaml` (format, clippy, testy przez `cargo-nextest`, `masz check`, `cargo-deny`,
`gitleaks`, `trivy`), `release.yaml` (na `main`: obraz do GHCR, skan i SBOM, obok kontroli), `publish.yaml` (etykieta
`main` obrazu, gdy obie poprzednie są zielone) i `image-pr.yaml` (PR, który zmienia przepis obrazu: budowa bez
wypychania).

## Znane odstępstwa

Brak własnych. Wspólne odstępstwa szablonu: rejestr w `PioxolotlCori/standards` (`docs/deviations.md`).
