# Zasady dla agentów

Standard nowej Cori: `PioxolotlCori/standards` (`docs/rust.md`, `docs/security.md`, rejestr odstępstw
`docs/deviations.md`). Tutaj tylko to, czego nie sprawdza CI.

- Każda zmiana zachowania zaczyna się od zmiany OpenSpec w `openspec/changes/<id>/` (proces maszynowni: `zmiana`,
  `plan`, `buduj`, `zamknij`; klasy Z1-Z3 z ADR 0014 maszynowni); obowiązujące wymagania są w
  [openspec/specs/](openspec/specs/zycie-procesu/spec.md). Test scenariusza ma znacznik `// spec: SVC-NNN.n`,
  komentarz `// Defect: ...` (co by przeszło bez tego testu) i przynajmniej jedną asercję (pilnuje `tests/docs.rs`).
- Najpierw gotowe: zanim napiszesz coś sam, szukasz utrzymywanej biblioteki z katalogu standardu.
- Kod, komentarze i logi po angielsku; teksty dla ludzi poza kodem; dokumentacja po polsku.
- `#[expect(lint, reason = "...")]` wolno, `#[allow]` i `unsafe` nie. Funkcja do 60 linii, plik do 400.
- Konfiguracja tylko przez `Config::from_source`; kod nie czyta środowiska bezpośrednio.
- Migracje tylko dopisują; nowa kolumna = wiersz w `docs/baza.md` (pilnuje test).
- Sekretów nie czytasz ani nie wypisujesz; wpisuje je człowiek.
- Odstępstwo od standardu = wpis w rejestrze odstępstw w `standards` z powodem, ryzykiem i wyzwalaczem powrotu.
- Przed wypchnięciem uruchom lokalnie kontrole z [README.md](README.md#rozwój).
