## Zadanie 2

### 1. Tożsamość procesu po `execve(2)`

Przed `execve(2)`: `ruid = 1000`, `euid = 1000` (zwykły użytkownik).

Plik `su` należy do `root` (`uid = 0`) i ma ustawiony bit `set-uid`, więc przy `execve(2)` jądro:

- zostawia `ruid = 1000` (pamięta, kto naprawdę uruchomił program),
- ustawia `euid = 0` na UID właściciela pliku (proces dostaje uprawnienia roota),
- kopiuje nowy `euid` do `suid = 0` (saved set-user-ID).

Na starcie `su` ma tożsamość: `ruid = 1000, euid = 0, suid = 0`. Dzięki `euid == 0` może czytać `/etc/shadow` i zmieniać UID/GID, a dzięki `ruid == 1000` (`getuid() != 0`) wie, że uruchomił go zwykły użytkownik i trzeba poprosić o hasło.

### 2. Działanie uproszczonego `su`

1. Ustalenie docelowego użytkownika:
   - Jeśli podano nazwę w argumencie (np. `su janek`), przełączamy się na `janek`; bez argumentu domyślnym celem jest `root`.

2. Odczyt bazy danych użytkowników:
   - `getpwnam(3)` czyta wpis użytkownika z `/etc/passwd` (plik czytelny dla każdego) i zwraca `struct passwd` z polami `pw_uid`, `pw_gid`, `pw_dir`, `pw_shell`. W polu hasła `pw_passwd` jest zwykle tylko znak `'x'`.
   - `getspnam(3)` czyta wpis z `/etc/shadow` (dostępny tylko dla roota, stąd potrzebne `euid == 0`) i zwraca `struct spwd` z właściwym zahaszowanym hasłem `sp_pwdp`.

3. Odczyt i sprawdzenie hasła (gdy `getuid() != 0`, bo root nie musi podawać hasła):
   - `getpass(3)` wyłącza wyświetlanie znaków na terminalu (echo) i wczytuje hasło od użytkownika.
   - `crypt(3)` bierze wpisane hasło oraz `sp->sp_pwdp`, wyciąga z początku `sp_pwdp` algorytm i sól, liczy skrót hasła z tą samą solą i zwraca wynik w tym samym formacie.
   - `strcmp(3)` porównuje wynik `crypt(3)` z `sp->sp_pwdp`. Zgodność oznacza poprawne uwierzytelnienie.

4. Zmiana tożsamości procesu (ważna kolejność):
   - `initgroups(pw->pw_name, pw->pw_gid)` (pod spodem `setgroups(2)`) czyta `/etc/group` i ustawia wszystkie grupy dodatkowe docelowego użytkownika.
   - `setgid(pw->pw_gid)` ustawia `rgid`, `egid` i `sgid` na grupę główną docelowego użytkownika.
   - `setuid(pw->pw_uid)` wywołane jako root (`euid == 0`) ustawia jednocześnie `ruid`, `euid` i `suid` na `pw->pw_uid`, nieodwracalnie oddając uprawnienia roota (chyba że celem był sam `root`).
   - `setuid` musi być na samym końcu: gdyby wywołać je przed `initgroups` i `setgid`, proces od razu straciłby uprawnienia roota i zmiana grup zakończyłaby się błędem.

5. Uruchomienie powłoki:
   - Ustawienie zmiennych środowiskowych nowego użytkownika (`HOME`, `USER`, `LOGNAME`, `SHELL`, ewentualnie `PATH`).
   - `execve(2)` (lub `execvp(3)`) zastępuje proces `su` powłoką docelowego użytkownika (`pw->pw_shell`, domyślnie `/bin/sh`).
