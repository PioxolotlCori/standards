# Lista zmian

Zmiany szablonu usługi (`templates/rust-service`, `templates/new-service.sh`) i dokumentacji standardu, od najnowszych.

## 2026-12-31

- Nowe repo usługi: `templates/hooks-setup.py` sprawdza i zakłada webhooki na GitHubie, do Atlasa (`push`) i do deployera
  (`status`), zamiast ręcznego `gh api` z `docs/template.md`. Istniejące repozytoria można nim sprawdzić (`--check`).
- Nazwy repozytoriów: słowa `android` i `chat`. Rejestr odstępstw: O-30, aplikacja `cori-android` w Kotlinie bez szablonu. O-31, zapytania SQL w `cori-chat`.
- Szablon usługi: maszynownia `v0.7.0`. Do przyjęcia wystarcza recenzja innego modelu niż autorka, a przy najwyższej klasie
  ryzyka notatka mówi, co sprawdzono pod kątem bezpieczeństwa. Istniejące usługi podbijają wersję przy kolejnych zmianach.

## 2026-12-30

- Szablon usługi: wydanie nie pada od chwilowego błędu rejestru obrazów. Kroki `digest` i `scanned` ponawiają rozmowę z
  rejestrem jak `publish.yaml`, a skan ponawia tylko nieudane pobranie obrazu; znaleziona podatność i nieznany błąd
  zatrzymują wydanie od razu. Istniejące usługi przenoszą to przy kolejnych zmianach.
- Licznik użycia (`docs/usage.md`): nie liczymy logowania ani komend administracyjnych; w usłudze z bazą zapis ma limit
  czasu i idzie najwyżej jeden naraz.
- Licznik użycia funkcji: nowy rozdział `docs/usage.md`, moduł `usage` w szablonie usługi (zamknięta lista funkcji,
  magazyn w pliku dla usług bez bazy, lista nieużywanych od 90 dni) ze specyfikacją `licznik-uzycia` i testami, punkt
  w definicji „gotowe”. Istniejące usługi dokładają go przy kolejnych zmianach.
- Rejestr odstępstw: wpis o stronie `cori-swm` (O-29), a w O-20 informacja, że testy w przeglądarce ma już pierwsza usługa.
- Szablon usługi: potok w czterech plikach `.woodpecker/` zamiast jednego `.woodpecker.yaml`. Kontrole (`ci.yaml`) mają
  pamięć podręczną kompilacji w wolumenach (limit 4 GB na repo), obraz powstaje i jest skanowany obok testów
  (`release.yaml`), a `publish.yaml` przestawia etykietę `main` w dwóch krokach zamiast trzech, z tymi samymi
  zabezpieczeniami. Repo potrzebuje „trusted volumes” (`templates/ci-setup.py`). Istniejącą usługę przenosi
  `templates/split-pipeline.py`. Test skryptów wydania: `templates/test-release-steps.sh`.
- Szablon usługi: maszynownia `v0.6.0`. Przyjęcie zmiany wymaga pytania do właściciela o najważniejsze założenia i podglądu
  wyglądu po pierwszym kroku, a notatka recenzji mówi, co znaleziono.
- **Wydanie `v0.2.0`**; nowe repozytoria startują z tą wersją w `.masz/wersje.toml`.
- Szablon usługi: CI pobiera kod przez SSH własnym kluczem repozytorium, tylko do odczytu (sekret `clone_ssh_key`), a nie
  tokenem GitHuba, który odnawia się co 8 godzin. Klucz zakłada `templates/ci-clone-key.py`; istniejąca usługa potrzebuje
  go przed przeniesieniem tej zmiany.
- Dokumentacja: `docs/template.md` mówi, jak zrobić obraz z dużym, niezmiennym plikiem, żeby serwer nie pobierał go
  przy każdym wydaniu.
- Dokumentacja: `docs/documentation.md` ma dwie zasady połączeń w `service.app.yaml`: `to` i `from` to usługa na drugim
  końcu (nie pośrednik), a połączenie opisuje strona, która je otwiera.
- Dokumentacja: `docs/documentation.md` mówi, że diagramy pilnuje reguła L7 (`masz check` od maszynowni v0.5.0), co
  sprawdza, a czego nie; dochodzą: dozwolony wycinek składni, połączenia przez pośrednika i domyślnie wyłączone,
  czytelność na telefonie i polecenie do narysowania diagramów.
- Szablon usługi: maszynownia `v0.5.0` i włączona reguła L7 (`[architecture]` w `.masz/config.toml`).
- Dokumentacja: nowa strona `docs/documentation.md` (standard dokumentacji usług: co i gdzie, co pilnuje zgodności,
  zasady diagramów). Reguły w `masz check`, która by je wymuszała, jeszcze nie ma.
- Szablon usługi: `docs/arch.md` ma dwa obowiązkowe diagramy Mermaid (składniki i przepływ).

## 2026-12-29

- Szablon usługi: krok `masz` przy `push` na `main` i przy uruchomieniu ręcznym porównuje z pierwszym rodzicem commita
  (`HEAD^1`), nie z `CI_PREV_COMMIT_SHA`. Ta zmienna bywa głową scalonego PR, więc `masz check` nie widział zmiany i obraz
  powstawał mimo czerwonego PR. Gdy rodzica nie ma w klonie (płytki klon), krok jest czerwony. Test fragmentu:
  `templates/test-masz-base.sh`. Istniejące usługi mają ten sam fragment i trzeba go w nich poprawić osobną zmianą.

## 2026-12-28

- `templates/new-service.sh` odrzuca nazwę ze słowem spoza listy `templates/name-words.txt` (nazwy są po angielsku); test
  w `templates/test-new-service.sh`, uruchamiany w CI.
- Dokumentacja: `docs/template.md` mówi, że nazwy repozytoriów są po angielsku, a po polsku to, co widzi rodzina.
- Szablon usługi: hak paniki zapisuje w logu tylko miejsce (plik, wiersz, kolumna); nowy moduł `logging` z testem.

## 2026-12-27

- Szablon usługi: maszynownia `v0.4.0` w `.masz/wersje.toml` (uproszczone zasady, ADR 0019 maszynowni). Nowa usługa nie
  prowadzi listy zaległych recenzji.

## 2026-12-26

- Dokumentacja: `docs/deviations.md` ma odstępstwo O-22 (publiczne strony `cori-www` i zasilająca je `cori-redakcja`:
  `maud`, własny wygląd, brak testów w przeglądarce i OTLP), a `docs/ui.md` odsyła do niego przy bibliotekach szablonów.
- Dokumentacja: `docs/deviations.md` ma odstępstwo O-21 (kolejka zleceń dla węzłów w Postgresie i długie odpytywanie
  zamiast NATS); wyzwalacz O-02 nie wskazuje już węzłów.

## 2026-12-25

- Dokumentacja: `docs/ui.md` zyskał sekcje „HTML w Rust” (to, co robią `cori-tasks` i `cori-scheduler`), „JavaScript” (kiedy i jak, dla Atlasa) i „Testy ekranów”; `docs/deviations.md` ma odstępstwo O-20 (brak testów Playwrighta w `e2e/`).
- Szablon: `service.app.yaml` ma `kind: service` zamiast `kind: app`. `app` nie jest rodzajem w schemacie manifestu
  (`schemas/service.app.schema.json` w `Pioxolotl/InfraAutomation` dopuszcza `infra`, `service`, `site`, `tool`);
  manifest z `app` nie przechodzi walidacji. Usługi założone wcześniej z szablonu (`cori-tasks`, `cori-chores` i inne)
  mają jeszcze `kind: app` i trzeba im to poprawić osobną zmianą.
- Dokumentacja: `docs/template.md` podaje dozwolone rodzaje w manifeście.
- Sprawdzenie szablonu z działającymi usługami (`cori-tasks`, `cori-chores`, `cori-scheduler`, `cori-alerts`,
  `cori-lens`): maszynownia `v0.2.2` (najnowsze wydanie) i standard `v0.1.1` w `.masz/wersje.toml` zgadzają się
  z usługami; `.woodpecker.yaml` różni się od `cori-tasks` i `cori-chores` tylko serwerem Postgres do testów.
