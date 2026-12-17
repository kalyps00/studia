# Systemy operacyjne 

### Lista zadań nr 9 

### Na zajęcia 15-17 grudnia 2026 

Należy przygotować się do zajęć czytając następujące materiały: [1, rozdział 9.8], [2, rozdział 8.11], [3, rozdział 38 i 49], [4, rozdziały 3.3, 3.5, 10.7]. 

**UWAGA!** W trakcie prezentacji należy być gotowym do zdefiniowania pojęć oznaczonych **wytłuszczoną** czcionką. 

**Zadanie 1.** Jaką rolę pełnią bity uprawnień « `rwx` » dla katalogów w systemach uniksowych? Opisz znaczenie bitów « `set-gid` » i « `sticky` » dla katalogów. Napisz w pseudokodzie i zreferuj procedurę « `bool my_access(struct stat *sb, int mode)` ». Pierwszy i drugi argument opisano odpowiednio w [`stat(2)`](http://man7.org/linux/man-pages/man2/stat.2.html) i [`access(2)`](http://man7.org/linux/man-pages/man2/access.2.html) . Dla procesu o tożsamości zadanej przez [`getuid(2)`](http://man7.org/linux/man-pages/man2/getuid.2.html) i [`getgroups(2)`](http://man7.org/linux/man-pages/man2/getgroups.2.html) procedura « `my_access` » sprawdza czy proces ma **upoważniony** dostęp « `mode` » do pliku o metadanych wczytanych do « `sb` ». 

**Wskazówka:** Rozważ uprawnienia katalogu « `/usr/local` » i « `/tmp` ». 

**Zadanie 2.** Właścicielem pliku programu [`su(1)`](http://man7.org/linux/man-pages/man1/su.1.html) jest « `root` », a plik ma ustawiony bit « `set-uid` ». Jaką tożsamość będzie miał na początku proces wykonujący « `su` », jeśli przed [`execve(2)`](http://man7.org/linux/man-pages/man2/execve.2.html) było `ruid=1000, euid=1000` ? 

Zreferuj działanie uproszczonej wersji programu `su`<sup>1</sup> zakładając, że wszystkie wywołania systemowe kończą się bez błędów, a użytkownik zdołał się **uwierzytelnić** . Skoncentruj się na funkcjach czytających bazę danych użytkowników, odczytujących i sprawdzających hasło, oraz zmieniających tożsamość procesu. 

**Zadanie 3.** Na podstawie [3, 49.1] wyjaśnij słuchaczom różnicę między **odwzorowaniami plików w pamięć** (ang. _memory-mapped files_ ) i **odwzorowaniami pamięci anonimowej** (ang. _anonymous mappings_ ). Jaką zawartością wypełniana jest pamięć wirtualna należąca do tychże odwzorowań? Czym różni się odwzorowanie **prywatne** od **dzielonego** ? Czy pamięć obiektów odwzorowanych prywatnie może być współdzielona? Czemu można tworzyć odwzorowania plików urządzeń blokowych w pamięć, a znakowych nie? Co się stanie, jeśli zmapujemy do pamięci wirtualnej zawartość pliku « `/dev/mem` »? 

**Wskazówka:** Jądro może udostępniać pamięć karty graficznej albo partycję dysku jako urządzenie blokowe. 

**Zadanie 4.** Uruchom używany przez Ciebie terminal i przy pomocy polecenia « `cat /proc/<pid>/status | egrep 'Vm|Rss'` » wyświetl jego zużycie pamięci. Na podstawie podręcznika [`proc_pid_status(5)`](http://man7.org/linux/man-pages/man5/proc_pid_status.5.html) wyjaśnij znaczenie poszczególnych pól. Przypomnij jaka jest różnica między **zbiorem roboczym** i **rezydentnym** procesu. Napisz krótki skrypt (np. w języku `Python` lub `awk(1)` ), który wyznaczy sumę « `VmSize` » i osobno sumę « `VmRSS` » wszystkich procesów. Czemu ta druga wartość nie pokrywa się z rozmiarem używanej pamięci raportowanym przez polecenie « `vmstat -s` »? 

**Zadanie 5.** Na podstawie [1, 9.7.2], opisz algorytm obsługi błędu stronicowania w systemie Linux w wersji 6.0. Jakie informacje musi dostarczyć procesor, żeby można było wykonać procedurę obsługi błędu stronicowania? Do czego służą pola struktury jądra « `mm_struct::pgd` » i « `mm_struct::mmap` » zdefiniowane w pliku `include/linux/mm_types.h` ? Kiedy jądro wyśle procesowi sygnał `SIGSEGV` z kodem « `SEGV_MAPERR` » lub « `SEGV_ACCERR` »? W jakiej sytuacji wystąpi **pomniejsza usterka strony** (ang. _minor page fault_ ) lub **poważna usterka strony** (ang. _major page fault_ )? Jaką rolę pełni w systemie **bufor stron** (ang. _page cache_ )? 

**Wskazówka:** Interesuje nas wysokopoziomowy algorytm/idea. Nie trzeba pokazywać funkcji z jądra Linuksa. 

**Zadanie 6.** Chcemy rozszerzyć algorytm z poprzedniego zadania o obsługę **kopiowania przy zapisie** (ang. _copy on write_ ). W przestrzeni adresowej procesu utworzono odwzorowania prywatne segmentów pliku wykonywalnego `ELF` . Rozważmy kilkustronicowy segment danych _D_ przechowujący sekcję « `.data` ». Wiele procesów wykonuje ten sam program, zatem każdy może zmodyfikować dowolną stronę w swoim segmencie _D_ . 

> 1 https://git.suckless.org/ubase/file/su.c.html 

Na podstawie `include/linux/mm.h` powiedz jakie wartości może przyjąć « `vm_flag` ». Jakie wartości dla architektury x86 może przyjąć « `vm_page_prot` »?<sup>23</sup> Jaka jest różnica pomiędzy « `vm_flag` » i « `vm_page_prot` » z « `vm_area_struct` »? 

Jakie flagi jądro powinno przechować w polach « `vm_page_prot` » i « `vm_flags` » aby opisać segment _D_ ? Jak jądro zmodyfikuje « `mm_struct::pgd` » w trakcie pierwszego odczytu ze strony _p_ należącej do _D_ , a jak w trakcie późniejszego pierwszego zapisu do _p_ ? Co jądro musi zrobić z tablicą stron procesu, który zawołał [`fork(2)`](http://man7.org/linux/man-pages/man2/fork.2.html) ? 

**Wskazówka:** Możesz założyć, że jądro pamięta listę stron używanych przez dany segment. 

**Wskazówka 2:** Tak jak w poprzednim zadaniu interesuje nas wysokopoziomowy algorytm/idea. Nie trzeba pokazywać funkcji z jądra Linuksa. 

**Zadanie 7 (bonus).** Opisz algorytm obsługi błędu stronicowania w systemie Linux w wersji 6.1 lub nowszej. Do czego służy struktura jądra « `mm_struct::mm_mt` » zdefiniowana w pliku `include/linux/mm_types.h` ? Czym jest Maple Tree i czemu zostało wprowadzone? 

Mogą się przydać następujące materiały: 

- [Introducing maple trees](https://lwn.net/Articles/845507/)<sup>5</sup> 

- [Maple Tree: VMA Management Data Structure](https://kernel-internals.org/mm/maple-tree/)<sup>6</sup> 

Ściągnij ze strony przedmiotu archiwum « `so26_lista_9.tar.gz` », następnie rozpakuj i zapoznaj się z dostarczonymi plikami. **UWAGA!** Można modyfikować tylko te fragmenty programów, które zostały oznaczone w komentarzu napisem « `TODO` ». Pamiętaj o użyciu odpowiednich funkcji opakowujących (ang. _wrapper_ ) z biblioteki « `libcsapp` ». 

**Zadanie 8.** Program « `id` » drukuje na standardowe wyjście **tożsamość** , z którą został utworzony, np.: 

- 1 `$ id` 

- 2 `uid=1000(cahir) gid=1000(cahir) groups=1000(cahir),20(dialout),24(cdrom),25(floppy),` 

- 3 `27(sudo),29(audio),30(dip),44(video),46(plugdev),108(netdev),123(vboxusers),999(docker)` 

Uzupełnij procedurę « `getid` » tak by zwracała identyfikator użytkownika [`getuid(2)`](http://man7.org/linux/man-pages/man2/getuid.2.html) , identyfikator grupy [`getgid(2)`](http://man7.org/linux/man-pages/man2/getgid.2.html) oraz tablicę identyfikatorów i liczbę grup dodatkowych [`getgroups(2)`](http://man7.org/linux/man-pages/man2/getgroups.2.html) . Nie możesz z góry założyć liczby grup, do których należy użytkownik. Dlatego należy stopniowo zwiększać rozmiar tablicy « `gids` » przy pomocy [`realloc(3)`](http://man7.org/linux/man-pages/man3/realloc.3.html) , aż pomieści rezultat wywołania « `getgroups` ». Należy również uzupełnić ciało procedur « `uidname` » i « `gidname` » korzystając odpowiednio z [`getpwuid(3)`](http://man7.org/linux/man-pages/man3/getpwuid.3.html) i [`getgrgid(3)`](http://man7.org/linux/man-pages/man3/getgrgid.3.html) . 

> 2Jest to « `vm_prot` » z CSAPP. 

> 3Definicja znajduje się w pliku `arch/x86/include/asm/pgtable_types.h` , a przydatny może być artykuł [x86-64 Page](https://kernel-internals.org/arch/x86/page-tables/) Tables<sup>4</sup> . 

> 5 https://lwn.net/Articles/845507/ 

> 6 https://kernel-internals.org/mm/maple-tree/ 

## **Literatura** 

- [1] „ _Computer Systems: A Programmer’s Perspective_ ” Randal E. Bryant, David R. O’Hallaron Pearson Education Limited; 3rd edition; 2016 

- [2] „ _Advanced Programming in the UNIX Environment_ ” W. Richard Stevens, Stephen A. Rago Addison-Wesley Professional; 3rd edition; 2013 

- [3] „ _The Linux Programming Interface: A Linux and UNIX System Programming Handbook_ ” Michael Kerrisk 

No Starch Press; 1st edition; 2010 

- [4] „ _Systemy operacyjne_ ” Andrew S. Tanenbaum, Herbert Bos Helion; wydanie czwarte; 2015 

- [5] „ _Operating Systems: Three Easy Pieces_ ” Remzi H. Arpaci-Dusseau and Andrea C. Arpaci-Dusseau https://pages.cs.wisc.edu/~remzi/OSTEP/ 

