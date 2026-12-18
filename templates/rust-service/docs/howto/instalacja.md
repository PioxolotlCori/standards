# Instalacja od zera: cori-service-template

[← Dokumentacja](../README.md)

Stan na: RRRR-MM-DD. Co usługa robi sama przy starcie (migracje, zakładanie zasobów), robi idempotentnie;
tutaj są tylko kroki, których nie da się zautomatyzować, z pułapkami, na które wpadliśmy.

## Wymagania

| Co | Skąd |
|---|---|
| obraz `ghcr.io/pioxolotlcori/service-template` | CI tego repo |
| sekrety | wpisuje właściciel instalacji (`edit_secret.py` w `Pioxolotl/InfraAutomation`) |

## Kroki

1. Stack w `Pioxolotl/InfraAutomation` (`hosts/<host>/services/<stack>/`), z `service.deploy.yaml`.
2. Sekrety: lista zmiennych z [service.app.yaml](../../service.app.yaml) (`auth.secrets`).
3. Wdrożenie przez deployer; sprawdzenie: kontener `healthy`, wpis w Atlasie.

## Pułapki

Brak (uzupełniamy przy każdej instalacji).
