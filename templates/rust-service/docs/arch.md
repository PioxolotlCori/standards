# Architektura: cori-service-template

[← Dokumentacja](README.md)

Dwa diagramy poniżej są obowiązkowe (standard: `docs/documentation.md` w `PioxolotlCori/standards`); popraw je
razem z kodem. `masz check` (reguła L7) oblewa, gdy któregoś brakuje albo połączenia z `service.app.yaml` nie ma na
diagramie składników.

## Składniki

| Składnik | Gdzie | Rola |
|---|---|---|
| `main.rs` | binarka | logi JSON, hak paniki, sygnały, podkomendy `run` i `health` |
| `logging` | biblioteka | co hak paniki zapisuje w logu: tylko miejsce (plik, wiersz, kolumna) |
| `config` | biblioteka | konfiguracja ze źródła nazwanych wartości (środowisko albo mapa w testach) |
| `health` | biblioteka | plik bicia serca i jego sprawdzenie |
| `usage` | biblioteka | licznik użycia funkcji: zamknięta lista, raport nieużywanych; usługa podłącza go przy pierwszej funkcji |

```mermaid
flowchart LR
    Env["zmienne środowiska"]
    Docker["nadzorca kontenera (Docker)"]
    subgraph Binary["cori-service-template"]
        Config["odczyt ustawień"]
        Run["praca usługi"]
        Health["sprawdzenie żywotności (health)"]
        Panic["obsługa paniki"]
    end
    Beat[("plik bicia serca")]
    Logs["logi JSON na wyjściu"]
    Env --> Config
    Config --> Run
    Config --> Health
    Run -->|"zapisuje"| Beat
    Health -->|"sprawdza wiek"| Beat
    Run --> Logs
    Panic -->|"tylko miejsce w kodzie"| Logs
    Docker -->|"SIGTERM"| Run
    Docker -->|"HEALTHCHECK"| Health
```

## Przepływ

Typowe zdarzenie: nadzorca kontenera sprawdza, czy usługa żyje. Usługa z własną pracą zastępuje ten diagram swoim
typowym zdarzeniem (wejście, zapis, wyjście).

```mermaid
sequenceDiagram
    participant R as usługa
    participant F as plik bicia serca
    participant H as polecenie health
    participant D as Docker
    R->>F: zapis co CORI_HEARTBEAT_SECS sekund
    D->>H: HEALTHCHECK co 60 sekund
    H->>F: kiedy był ostatni zapis?
    F-->>H: czas zapisu
    alt nie starszy niż pięć odstępów
        H-->>D: kod 0, kontener zdrowy
    else brak pliku albo za stary
        H-->>D: błąd, kontener niezdrowy
    end
```

## Granice

Z kim usługa rozmawia (kontrakty, protokoły) i czego nie robi. Połączenia sieciowe opisuje
[service.app.yaml](../service.app.yaml).
