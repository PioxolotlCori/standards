# Specyfikacja: życie procesu

## Purpose

Wspólne dla każdej usługi z szablonu: kontener sprawdza żywotność podkomendą `health`, nadzorca restartuje proces,
a zatrzymanie jest czyste. Wymagania samej usługi (komu służy i po co, co jest poza zakresem) dostają osobne
zdolności w `openspec/specs/<zdolność>/spec.md`, każda z własnym prefiksem.

Stan: RRRR-MM-DD. Testy wskazują scenariusz znacznikiem `// spec: SVC-NNN.n`; `masz check` (U2-U4) i test
`tests/docs.rs` oblewają scenariusz bez testu.

## Requirements

### Requirement: Bicie serca i sprawdzenie żywotności

**ID**: SVC-001

Działająca usługa MUST zapisywać plik bicia serca co `CORI_HEARTBEAT_SECS` sekund, a podkomenda `health` MUST
kończyć się kodem 0 tylko wtedy, gdy plik jest młodszy niż pięć odstępów.

#### Scenario: SVC-001.1 Działająca usługa jest zdrowa, brak bicia serca nie

- **GIVEN** usługa działa i zapisała plik bicia serca
- **WHEN** kontener uruchamia `health`
- **THEN** `health` kończy się kodem 0
- **AND** gdy pliku nie ma albo jest starszy niż pięć odstępów, `health` kończy się kodem 1

### Requirement: Sprawdzenie konfiguracji przy starcie

**ID**: SVC-002

Błędna wartość zmiennej konfiguracji MUST zatrzymać start, a komunikat błędu MUST podać nazwę zmiennej.

#### Scenario: SVC-002.1 Błędna wartość zatrzymuje start

- **GIVEN** `CORI_HEARTBEAT_SECS` ma wartość, która nie jest dodatnią liczbą sekund
- **WHEN** usługa startuje
- **THEN** proces kończy się błędem
- **AND** komunikat błędu zawiera `CORI_HEARTBEAT_SECS`

### Requirement: Czyste zatrzymanie

**ID**: SVC-003

Usługa MUST kończyć się po SIGTERM z kodem 0, w czasie krótszym niż limit zatrzymania kontenera (10 s).

#### Scenario: SVC-003.1 SIGTERM kończy usługę czysto

- **GIVEN** usługa działa
- **WHEN** dostaje SIGTERM
- **THEN** kończy się z kodem 0 w czasie krótszym niż 10 s
