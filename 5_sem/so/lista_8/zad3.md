## Zadanie 3

### 1. Dlaczego zasada najmniejszych uprawnień

Każdy błąd w programie uprzywilejowanym (np. przepełnienie bufora, błąd logiczny, race condition) może zostać wykorzystany przez atakującego do przejęcia pełnych uprawnień programu. Działanie z minimalnym zestawem uprawnień i przez jak najkrótszy czas ogranicza skalę szkód w razie błędu.

### 2. Wytyczne projektowania programów uprzywilejowanych

- Zrzucanie uprawnień: tymczasowo zrzucaj uprawnienia (`seteuid(getuid())`), gdy nie są akurat potrzebne, i porzucaj je nieodwracalnie (`setuid` / `setresuid`), gdy nie będą już nigdy potrzebne (szczególnie przed `execve`).
- Minimalizacja kodu uprzywilejowanego: trzymaj krytyczny kod jak najkrótszy lub wydziel go do małego procesu pomocniczego (reszta działa bez uprawnień).
- Unikanie powłoki i czyszczenie środowiska: nie używaj `system(3)` ani `popen(3)`; przed `execve` wyczyść zmienne środowiskowe (`PATH`, `IFS`, `LD_PRELOAD`) i zamknij zbędne deskryptory (`O_CLOEXEC`).
- Walidacja danych wejściowych: dokładnie sprawdzaj argumenty, ścieżki (uwaga na `..`, symlinki, ataki TOCTOU) i nie ufaj plikom w katalogach współdzielonych (`/tmp`).
- Bezpieczne operacje na plikach i sygnałach: ustaw restrykcyjny `umask`, nie pozwalaj na zrzuty pamięci (_core dumps_) z wrażliwymi danymi, uważaj na limity zasobów (`RLIMIT`).

### 3. Dlaczego tradycyjny model Uniksa jest niewystarczający (§39.1)?

Jest to model wszystko albo nic - proces albo jest zwykłym użytkownikiem, albo ma `euid == 0` (root) i nieograniczoną władzę nad całym systemem. Program, który potrzebuje tylko jednej drobnej rzeczy (np. `ping` surowych gniazd), musiał dostać pełne uprawnienia roota, co łamie zasadę najmniejszych uprawnień.

### 4. Jak naprawiają to zdolności (_capabilities_)?

Linux dzieli uprawnienia superużytkownika na kilkadziesiąt niezależnych, drobnych zdolności. Zamiast dawać programowi pełnego roota, przypisuje mu się wyłącznie konkretną zdolność, której potrzebuje (np. `CAP_NET_RAW`). W razie włamania atakujący zyskuje tylko tę jedną możliwość, a nie kontrolę nad całym systemem.

### 5. Jakie sprawdzenia pomija jądro dla konkretnych zdolności?

- `CAP_DAC_READ_SEARCH`:
  - Pomija sprawdzanie uprawnień odczytu (`r`) dla plików oraz odczytu i przeszukiwania (`r`, `x`) dla katalogów (można czytać dowolne pliki i wchodzić do dowolnych katalogów).
  - Pozwala na użycie `open_by_handle_at(2)`.
- `CAP_KILL`:
  - Pomija sprawdzanie uprawnień przy wysyłaniu sygnałów (`kill(2)`, `sigqueue(3)`, `tkill(2)`, `tgkill(2)`) - proces może wysłać dowolny sygnał do dowolnego procesu.

### 6. Kiedy nieuprzywilejowany proces użytkownika może wysłać sygnał do innego procesu?

Gdy `ruid` lub `euid` nadawcy jest równy `ruid` lub `suid` odbiorcy.

- Wyjątek: sygnał `SIGCONT` można wysłać do dowolnego procesu należącego do tej samej sesji, niezależnie od UID.
