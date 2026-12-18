# Bezpieczeństwo

Podatność w `cori-service-template` albo w jego zależnościach zgłaszasz prywatnie właścicielowi repozytorium
(Piotrek), nie w publicznym zgłoszeniu. Zasady obsługi podatności, terminy napraw i zgłaszanie do CSIRT (CRA, NIS2)
opisuje `docs/security.md` w `PioxolotlCori/standards`.

| Co | Jak |
|---|---|
| zależności Rusta | `cargo-deny` (RustSec, licencje, źródła) w każdym potoku CI |
| obraz | `trivy` (HIGH i CRITICAL blokują), SBOM CycloneDX z `cargo-auditable` |
| sekrety w repo | `gitleaks` w każdym potoku CI |
