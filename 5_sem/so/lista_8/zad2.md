## Zadanie 2

### 1. Znaczenie identyfikatorów procesu

- `ruid` (Real UID):identyfikator użytkownika, który uruchomił proces (właściciel procesu).
- `euid` (Effective UID): identyfikator używany przez jądro do sprawdzania uprawnień procesu (np. dostęp do plików, wywołania systemowe). Proces jest uprzywilejowany, gdy `euid == 0`.
- `suid` (Saved set-user-ID): zapamiętana kopia `euid` (zwykle ustawiana przy `execve(2)` programu z bitem `set-user-ID`). Pozwala procesowi tymczasowo porzucić uprawnienia (zmienić `euid`), a potem do nich wrócić.

---

### 2. Zmiana tożsamości (stan początkowy: `ruid = 1000, euid = 0, suid = 0`)

Proces jest początkowo uprzywilejowany (`euid == 0`).

- (a) `setuid(2000)`
  - Nowy stan: `ruid = 2000`, `euid = 2000`, `suid = 2000`
  - Uzasadnienie (`man 2`): Dla procesu uprzywilejowanego `setuid(2)` ustawia wszystkie trzy identyfikatory (`ruid`, `euid`, `suid`) na podaną wartość wiec tracimy uprawnienia.

- (b) `setreuid(-1, 2000)`
  - Nowy stan: `ruid = 1000`, `euid = 2000`, `suid = 2000`
  - Uzasadnienie (`man 2`): `-1` pozostawia `ruid` bez zmian. Zgodnie z `setreuid(2)`, jeśli nowy `euid` (`2000`) różni się od poprzedniego `ruid` (`1000`), to `suid` również jest ustawiany na nowy `euid` (`2000`).

- (c) `seteuid(2000)`
  - Nowy stan: `ruid = 1000`, `euid = 2000`, `suid = 0`
  - Uzasadnienie (`man 2`): `seteuid(2)` zmienia wyłącznie `euid`. `ruid` i `suid` pozostają bez zmian (proces może później odzyskać roota przez `seteuid(0)`).

- (d) `setresuid(-1, 2000, 3000)`
  - Nowy stan: `ruid = 1000`, `euid = 2000`, `suid = 3000`
  - Uzasadnienie (`man 2`): `setresuid(2)` dla procesu uprzywilejowanego ustawia każdy z trzech ID bezpośrednio na podaną wartość (`-1` oznacza brak zmiany).

---

### 3. Czy proces `ruid = 0, euid = 1000, suid = 1000` jest uprzywilejowany?

Nie. O tym, czy proces jest uprzywilejowany w danym momencie, decyduje wyłącznie `euid == 0` (jądro sprawdza uprawnienia na podstawie `euid`). Ponieważ `euid = 1000`, proces nie ma obecnie uprawnień roota.

ale moze wrocic przez seteuid(0) bo ruid = 0
