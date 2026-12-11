## Zadanie 1

### 1. Zadania procedury `exit(3)`

1. Wywołuje funkcje zarejestrowane przez `atexit(3)` i `on_exit(3)` (w kolejności LIFO).
2. Opróżnia bufory (_flush_) wszystkich otwartych strumieni wyjściowych `stdio` i je zamyka.
3. Usuwa pliki tymczasowe utworzone przez `tmpfile(3)`.
4. Wywołuje `_exit(2)`, kończąc proces po stronie jądra i zwracając kod wyjścia.

### 2. Problemy z buforowaniem `stdio(3)` (bufory w przestrzeni użytkownika)

- `fork(2)`: Kopiuje przestrzeń adresową wraz z nieopróżnionymi buforami -> dane zostaną wypisane dwukrotnie (przez rodzica i potomka).
- `execve(2)`: Nadpisuje pamięć procesu nowym obrazem -> dane zalegające w buforach przepadaja
- `_exit(2)`: Kończy proces natychmiast w jądrze, bez opróżniania buforów `stdio` -> dane przepadaja

Jak zapobiec:

- Wywołać `fflush(NULL)` przed `fork(2)` i `execve(2)`.
- W procesie potomnym (np. po błędzie `execve`) wychodzić przez `_exit(2)`, by nie zdublować buforów rodzica.

### 3. Domyślne strategie buforowania `stdio`

- (a) Plik terminala: buforowanie liniami (`_IOLBF`).
- (b) Plik zwykły: buforowanie pełne (`_IOFBF`).
- (c) `stderr`: brak buforowania (`_IONBF`).

### 4. Bezpieczna obsługa `SIGINT` z opróżnieniem buforów

`fflush(3)` i `exit(3)` nie są _async-signal-safe_ (używają wewnętrznych blokad i struktur globalnych) — nie wolno ich wołać w handlerze sygnału.

1. Użyć globalnej flagi `volatile sig_atomic_t stop = 0;`.
2. Zarejestrować handler `SIGINT` przez `sigaction(2)` bez`SA_RESTART` (aby przerwać blokujące I/O z `EINTR`).
3. W handlerze ustawić tylko `stop = 1;`.
4. W głównej pętli sprawdzać flagę; po jej ustawieniu wyjść z pętli i w normalnym kontekście wywołać `fflush(NULL)` oraz `exit(0)`.

```c
volatile sig_atomic_t stop = 0;

void handler(int sig) {
    (void)sig;
    stop = 1;
}

int main(void) {
    struct sigaction sa = { .sa_handler = handler };
    //SA_RESTART =0 bo ianczje bysy wznowili
    sigaction(SIGINT, &sa, NULL);praca programu

    while (!stop) {
        /* prog */
    }

    fflush(NULL);
    return 0;
}
```
