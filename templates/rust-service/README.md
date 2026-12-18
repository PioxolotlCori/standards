# service-template

Jedno zdanie: czym jest usługa i komu służy. Repo prywatne, wszelkie prawa zastrzeżone.
Repo powstało z szablonu `templates/rust-service` w `PioxolotlCori/standards`.

| | |
|---|---|
| Specyfikacja | [docs/spec.md](docs/spec.md) (scenariusze `SVC-x.y`, testy mają znacznik `spec: SVC-x.y`) |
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
cargo test --locked --all-features
cargo deny --locked check
podman run --rm -v "$PWD:/repo" -w /repo ghcr.io/gitleaks/gitleaks:v8.30.1 dir . --redact --no-banner
podman run --rm -v "$PWD:/w" -w /w docker.io/woodpeckerci/woodpecker-cli:v3.21.0 lint .woodpecker.yaml
podman run --rm -v "$PWD:/app" -w /app docker.io/orhunp/git-cliff --output CHANGELOG.md   # lista zmian z commitów
```

Potok CI: [.woodpecker.yaml](.woodpecker.yaml) (format, clippy, testy, `cargo-deny`, `gitleaks`, `trivy`; w PR obraz
budowany bez wypychania, na `main` obraz do GHCR, skan obrazu i SBOM).

## Znane odstępstwa

Brak własnych. Wspólne odstępstwa szablonu: rejestr w `PioxolotlCori/standards` (`docs/deviations.md`).
