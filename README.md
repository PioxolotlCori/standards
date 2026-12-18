# standards

Standardy nowej Cori: reguły kodu w Rust, szablon repozytorium i potok CI, bezpieczeństwo i zgodność (CRA, NIS2,
RODO), rejestr odstępstw od modelu docelowego. Repo jest prywatne, wszelkie prawa zastrzeżone.

## Stan

Krok K0, 18.12.2026. Treść standardu powstaje w warsztacie i leży na razie poza repo, w folderze `idea/`
(pliki 08, 09 i 10). Trafi tutaj po uzgodnieniu szablonu repozytorium i sposobu użycia maszynowni.
Teraz repo sprawdza ścieżkę CI: GitHub → Woodpecker (`ci.maszlanka.pl`) → agent budujący. Repo aktywne w Woodpeckerze
od 18.12.2026.

## Zawartość

| Plik | Co w nim |
|---|---|
| [AGENTS.md](AGENTS.md) | zasady dla agentów pracujących w tym repo |
| [.woodpecker.yaml](.woodpecker.yaml) | potok CI: kontrola markdownu |
| [docs/](docs/README.md) | dokumentacja standardu (w budowie) |
