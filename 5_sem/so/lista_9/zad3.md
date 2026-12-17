## Zadanie 3

### 1. Odwzorowanie plików w pamięć vs pamięci anonimowej

- Odwzorowanie pliku (ang. memory-mapped file): mapuje wskazany fragment pliku (`fd`, `offset`) na obszar pamięci wirtualnej procesu.
- Odwzorowanie pamięci anonimowej (ang. anonymous mapping, `MAP_ANONYMOUS`, `fd = -1`): obszar pamięci wirtualnej niepowiązany z żadnym plikiem na dysku (w razie braku RAM-u strony trafiają na swap).

### 2. Czym wypełniana jest pamięć wirtualna?

- Odwzorowanie pliku: bajtami z odpowiadającego fragmentu pliku (wczytywanymi leniwie na żądanie - demand paging; reszta strony poza końcem pliku jest zerowana).
- Odwzorowanie anonimowe: zawsze zerami (żeby nie ujawnić danych innego procesu).

### 3. Odwzorowanie prywatne (`MAP_PRIVATE`) vs dzielone (`MAP_SHARED`)

- Prywatne (`MAP_PRIVATE`): zmiany w pamięci są widoczne tylko dla tego procesu i nie są zapisywane do pliku (realizowane przez copy-on-write).
  - Przykłady: ładowanie `.text`/`.data` plików ELF i bibliotek (plikowe), sterta / `malloc` i stosy (anonimowe).
- Dzielone (`MAP_SHARED`): zmiany są widoczne dla wszystkich procesów mapujących ten obiekt (wspólne ramki w RAM), a dla pliku zapisywane na dysk.
  - Przykłady: szybkie I/O i IPC między dowolnymi procesami (plikowe), IPC między procesami po `fork(2)` (anonimowe).

### 4. Czy pamięć obiektów odwzorowanych prywatnie może być współdzielona?

- Tak, dzięki copy-on-write (CoW). Dopóki procesy tylko czytają (np. kod ELF, `libc.so`, strony odziedziczone po `fork(2)`, początkowa strona zer), współdzielą te same fizyczne ramki jako tylko do odczytu. Prywatna kopia strony powstaje dopiero przy pierwszym zapisie.

### 5. Czemu można mapować urządzenia blokowe, a znakowych nie?

- Blokowe (np. partycja dysku, pamięć GPU): mają skończony rozmiar, adresowalne bloki o swobodnym dostępie (random access) i działają z page cache, więc jądro potrafi wczytać/zapisać dowolną stronę.
- Znakowe (np. terminal, klawiatura, port szeregowy): sekwencyjny strumień bajtów bez stałych adresów i cofania, nie da się ich traktować jak pamięć. (Wyjątki: pojedyncze sterowniki udostępniające rzeczywistą pamięć, np. `/dev/fb0`, `/dev/zero`, `/dev/mem`).

### 6. Co się stanie po zmapowaniu `/dev/mem`?

- `/dev/mem` udostępnia obraz fizycznej pamięci RAM i przestrzeni adresowej urządzeń (MMIO).
- Zmapowanie go (wymaga `root`) daje procesowi bezpośredni odczyt i zapis pod wybranymi adresami fizycznymi z pominięciem izolacji pamięci - można odczytać RAM innych procesów/jądra lub uszkodzić system (kernel panic). (Współczesny Linux domyślnie ogranicza dostęp przez `CONFIG_STRICT_DEVMEM` głównie do obszarów MMIO).
