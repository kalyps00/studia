## 1. Bity `rwx` dla katalogów

Katalog to plik mapujący nazwy na i-węzły, więc:

- `r` (read): listowanie nazw plików (`ls`, `readdir`). Bez `x` nie odczytasz metadanych (`stat`) ani zawartości.
- `w` (write): tworzenie, usuwanie (`unlink`) i zmiana nazw (`rename`) plików w katalogu. Wymaga `x`. (Do usunięcia pliku wystarcza `wx` na katalogu, nie trzeba praw do samego pliku).
- `x` (execute/search): przechodzenie przez katalog w ścieżce (`cd`, `stat`, otwarcie `kat/plik`). Samo `x` pozwala otworzyć plik, jeśli znasz jego nazwę.

## 2. Bity `set-gid` i `sticky` dla katalogów

- `set-gid` (`02000`, `s`/`S` u grupy): nowe pliki i podkatalogi dziedziczą GID po katalogu (zamiast `egid` procesu), a podkatalogi dziedziczą też sam bit `set-gid`.
  - Przykład: `/usr/local` (`drwxrwsr-x`, grupa `staff`) - wspólna instalacja programów bez ręcznego `chgrp`.
- `sticky` (`01000`, `t`/`T` u others): mimo prawa `wx` do katalogu, plik może usunąć/przemianować tylko: właściciel pliku, właściciel katalogu lub `root`.
  - Przykład: `/tmp` (`drwxrwxrwt`, `1777`) - każdy może tworzyć pliki, ale nie usunie cudzych.

## 3. Procedura `my_access(struct stat *sb, int mode)`

```c
bool in_group(gid_t gid) {
    if (getgid() == gid) return true;
    int n = getgroups(0, NULL);
    gid_t groups[n];
    getgroups(n, groups);
    for (int i = 0; i < n; i++)
        if (groups[i] == gid) return true;
    return false;
}

bool my_access(struct stat *sb, int mode) {
    if (mode == F_OK) return true;

    uid_t uid = getuid();
    if (uid == 0) { // root
        if ((mode & X_OK) && !S_ISDIR(sb->st_mode))
            return (sb->st_mode & (S_IXUSR | S_IXGRP | S_IXOTH)) != 0;
        return true;
    }

    int perms;
    if (uid == sb->st_uid)           perms = (sb->st_mode >> 6) & 07; // owner
    else if (in_group(sb->st_gid))   perms = (sb->st_mode >> 3) & 07; // group
    else                             perms = sb->st_mode & 07;        // others

    return (perms & mode) == mode;
}
```
