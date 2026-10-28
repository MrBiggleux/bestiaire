import type { TextesApplications } from '../../data/applications';

/** Tekstovi aplikacija na srpskom (latinica). */
export const applicationsSr: TextesApplications = {
  gitsune: {
    traduction: 'lisica',
    embleme: 'Kitsune-men, maska lisice sa japanskih festivala.',
    categorie: 'Git klijent',
    accroche: 'Elegantan i brz Git klijent: vizuelna jasnoća GitKrakena, efikasnost Forka.',
    description:
      'Gitsune objedinjuje istoriju, indeksiranje, konflikte, pull requestove i issue-e u brzom interfejsu, čak i na repozitorijumu od 50.000 komitova. Git je ugrađen: ništa drugo ne treba instalirati.',
    points: [
      {
        titre: 'Graf komitova',
        texte:
          'Obojen po granama, sa avatarima, tagovima i stashevima; virtualizovan da ostane gladak i na desetinama hiljada komitova.',
      },
      {
        titre: 'Indeksiranje po blokovima',
        texte:
          'Fajl po fajl ili blok po blok, diff u liniji ili uporedo, pomoćnik za rešavanje konflikata u tri panela.',
      },
      {
        titre: 'Pull requestovi i issue-i',
        texte:
          'Pull requestovi na GitHub-u, Azure DevOps-u i GitLab-u (pregledi, CI provere); issues i na Bitbucket-u; table sa prevlačenjem.',
      },
      {
        titre: 'Više naloga i SSH',
        texte:
          'Jedan nalog po repozitorijumu, tokeni u sistemskom privesku ključeva, generisanje ed25519 ključeva.',
      },
      {
        titre: 'Potpisani i konvencionalni komitovi',
        texte:
          'Potpisivanje OpenPGP, SSH ili X.509; pomoć pri pisanju Conventional Commits poruka, zaštićene grane.',
      },
      {
        titre: 'AI asistenti',
        texte:
          'Uputstva, skillovi i agenti za Claude, Copilot, Codex ili Cursor, uređeni i podeljeni sa timom.',
      },
    ],
    legendes: ['Graf komitova i detalji komita', 'Pull requestovi, uključujući nizove PR-ova'],
    presentation: [
      'Gitsune je za one koji dane provode u Gitu: programere, zadužene za izdanja, timove koji žongliraju između GitHuba, Azure DevOpsa i GitLaba. Svaki repozitorijum se otvara u svojoj kartici, sa grafom, granama i izmenama pred očima, a početni ekran podseća gde ste stali: šta još treba komitovati, povući ili poslati.',
      'Svakog dana štedi skakanje tamo-amo: indeksira se jedan blok umesto celog fajla, konflikt se rešava bez spoljnog editora, pregledi i CI provere prate se bez otvaranja pregledača. Rizični potezi, poput brisanja zaštićene grane ili prinudnog slanja na nju, uvek traže potvrdu.',
      'Brz i lokalan: mehanizam u Rustu ima ugrađen Git, ništa drugo ne treba instalirati, a interfejs ostaje gladak i na repozitorijumu od 50.000 komitova. Tokeni miruju u sistemskom privesku ključeva. Doterane teme, paleta komandi, ugrađena pomoć na francuskom, engleskom i srpskom: Git klijent koji je prijatno držati otvorenim.',
    ],
    fonctions: [
      {
        titre: 'Sve na prvi pogled',
        texte:
          'Početni ekran okuplja zakačene i nedavne repozitorijume, sa njihovom granom, izmenjenim fajlovima i komitovima ispred ili iza, pored vaših komitova u poslednjoj nedelji i mesecu.',
        puces: [
          'Radni prostori prikazani po strukturi foldera',
          'Kartice u grupama, sa bojama i oznakama, kao u Chromiumu',
          'Niz dana i mapa aktivnosti za dvanaest nedelja',
        ],
        legende:
          'Početni ekran Gitsunea: statistika komitova, zakačeni i nedavni repozitorijumi, radni prostor.',
      },
      {
        titre: 'Precizna istorija i diff',
        texte:
          'Potražite komit po poruci, autoru ili SHA, suzite graf na jednu granu, pa otvorite svaki izmenjeni fajl kao diff u liniji ili uporedo, sa isticanjem sintakse i podesivim kontekstom.',
        puces: [
          'Povezani issue-i i pull requestovi u detaljima',
          'Kretanje tastaturom između izmena i fajlova',
          'Statistika repozitorijuma: autori, aktivnost, radni sati',
        ],
        legende:
          'Uporedni diff fajla, pored detalja potpisanog komita i njegovih povezanih issue-a.',
      },
      {
        titre: 'Pažljivo sastavljeni komitovi',
        texte:
          'Indeksirajte ceo fajl ili samo neke njegove blokove, odbacite one kojima tu nije mesto, pa napišite poruku proverenu po konvenciji repozitorijuma pre komita, ili komita i slanja odjednom.',
        puces: [
          'Tip Conventional Commits dopunjen sa tastature',
          'Provera pravopisa u porukama komitova',
          'Amend i potpisivanje OpenPGP, SSH ili X.509',
        ],
        legende:
          'Izmenjeni fajl indeksiran blok po blok, sa porukom komita prepoznatom kao ispravnom.',
      },
      {
        titre: 'Konflikti rešeni na licu mesta',
        texte:
          'Kada se merge, rebase ili cherry-pick zaustavi, traka to javlja, a pomoćnik prolazi kroz konflikte jedan po jedan: naša, njihova, obe ili osnovna verzija, uz rezultat koji se može ručno menjati.',
        puces: [
          'Nastavak, preskakanje ili prekid tekuće operacije',
          'Obe verzije, bilo kojim redosledom',
          'Fajl indeksiran čim se označi kao rešen',
        ],
        legende: 'Pomoćnik za rešavanje konfliktnog merge-a, sa obe verzije zadržane u rezultatu.',
      },
      {
        titre: 'Issue-i i table tima',
        texte:
          'Issue-i sa GitHuba, GitLaba, Azure Boardsa i Bitbucketa filtriraju se, komentarišu i otvaraju bez napuštanja Gitsunea; kartice na GitHub Projects, GitLab tablama i Azure Boardsu pomeraju se prevlačenjem.',
        puces: [
          'Filteri po stanju, oznakama i „dodeljeni meni”',
          'Zatvaranje kao završen ili neplaniran',
          'Grana napravljena direktno za issue',
        ],
        legende: 'GitHub Projects tabla demo repozitorijuma, sa kolonama Todo, In progress i Done.',
      },
    ],
  },
  datanuki: {
    traduction: 'rakunopas',
    embleme: 'Tanuki sa listom kojim se, u pričama, preobražava.',
    categorie: 'Klijent za baze podataka',
    accroche: 'Brz i elegantan klijent za baze podataka, naslednik SQL Developera.',
    description:
      'Sedam mehanizama iza jednog interfejsa: SQL radni listovi, planovi izvršavanja, dizajn tabela, dijagrami i Entity Framework modeli. Lozinke ostaju u sistemskom privesku ključeva.',
    points: [
      {
        titre: 'Sedam baza, jedan interfejs',
        texte:
          'SQL Server, PostgreSQL, Oracle, MySQL, MariaDB, SQLite i DuckDB, uz mehanizam napisan u Rustu.',
      },
      {
        titre: 'SQL radni listovi',
        texte:
          'Dovršavanje prema klauzuli, izvršavanje naredbe pod kursorom, SQL*Plus komande, .sql fajlovi u svom kodiranju.',
      },
      {
        titre: 'Planovi izvršavanja',
        texte: 'Normalizovani i analizirani za svaku bazu: skupe operacije se odmah uočavaju.',
      },
      {
        titre: 'Vizuelni dizajn',
        texte:
          'Tabele, indeksi, strani ključevi, ograničenja i pogledi; skripta se pravi na dijalektu baze.',
      },
      {
        titre: 'Dijagrami',
        texte: 'Veze iscrtane mišem, poravnavanje, izvoz u PNG, SVG ili skriptu za kreiranje.',
      },
      {
        titre: 'Entity Framework',
        texte: 'EDMX modeli (EF 6) ažurirani bez gubitka vaših preimenovanja, i EF Core kod.',
      },
    ],
    legendes: [
      'Početna strana i konekcije',
      'Dijagram tabela i njihovih veza',
      'Plan izvršavanja SQL Server upita',
    ],
    presentation: [
      'Datanuki je namenjen svima koji dane provode u bazama podataka: programerima, administratorima, analitičarima. SQL Server u kancelariji, PostgreSQL na projektu, stara Oracle baza koju treba održavati, DuckDB fajl za brzu analizu: sve se otvara u istom prozoru, istim pokretima, bez menjanja alata i navika.',
      'U svakodnevnom radu ne smeta. Kartice i SQL radni listovi vraćaju se pri sledećem pokretanju, tamo gde ste ih ostavili; konekcije se slažu po fasciklama i boje, produkcija crvenom; mreža rezultata ostaje glatka i na dugim spiskovima. A lozinke nikad ne napuštaju sistemski privezak ključeva.',
      'Njegov duh je duh SQL Developera, samo lakši i elegantniji. Mehanizam napisan u Rustu izvršava upite, doteran interfejs nosi Darcula, Nord, Solarized ili sopstvene boje, a paneli se usidravaju gde god želite, kao u Visual Studiju. Govori francuski, engleski i srpski.',
    ],
    fonctions: [
      {
        titre: 'Editor koji čita upit',
        texte:
          'Automatsko dovršavanje nudi ono što ima smisla na mestu kursora: kolone spojenih tabela posle WHERE ili ON, kolone ciljne tabele posle UPDATE … SET, a tabele posle FROM ili JOIN.',
        puces: [
          'Bojenje sintakse prema dijalektu baze',
          'Naredba koja će se izvršiti unapred istaknuta',
          'Radni listovi i kartice vraćeni pri sledećem pokretanju',
        ],
        legende:
          'PostgreSQL radni list: posle WHERE, dovršavanje nudi kolone tabela customers i orders, iznad rezultata prethodnog upita.',
      },
      {
        titre: 'Oracle skripte kao u SQL*Plusu',
        texte:
          'SQL*Plus skripte se izvršavaju takve kakve jesu: PROMPT se ispisuje u konzoli, promenljive zamene traže se kada nedostaju, a skripte pozvane sa @fajl izvršavaju se redom, sa svojim argumentima.',
        puces: [
          'Podržani DEFINE, ACCEPT, VARIABLE i PRINT',
          'SPOOL izlaz oblikovan pomoću COLUMN i SET',
          'PL/SQL greške kompajliranja sa redom i kolonom',
        ],
        legende:
          'SQL*Plus skripta na demo Oracle bazi: konzola prikazuje PROMPT redove, pročitane redove i trajanje svake naredbe.',
      },
      {
        titre: 'Rezultati i transakcije pod kontrolom',
        texte:
          'Svaki upit čuva svoju karticu rezultata, do dvadeset njih, pa se SELECT-u vraćate bez ponovnog izvršavanja. U ručnom potvrđivanju, oznaka podseća na izmene na čekanju dok ne izaberete Potvrdi ili Poništi.',
        puces: [
          'Izvoz u Excel (.xlsx) i CSV, svi redovi',
          'Kopiranje vrednosti, reda ili kao INSERT',
          'Pitanje pre zatvaranja ili izlaska iz aplikacije',
        ],
        legende:
          'Demo PostgreSQL baza u ručnom potvrđivanju: dve kartice rezultata, oznaka transakcije na čekanju i meni za izvoz.',
      },
      {
        titre: 'Dizajn bez pisanja DDL-a',
        texte:
          'Prozori za dizajn prave ili menjaju tabele i poglede: kolone, indekse, strane ključeve, CHECK ograničenja. Skripta se piše na dijalektu baze, spremna za izvršavanje ili kopiranje u radni list.',
        puces: [
          'Automatsko povećanje prilagođeno svakoj bazi',
          'Ograničenja SQLite-a i DuckDB-a unapred naznačena',
          'Funkcije i procedure se izvršavaju sa parametrima',
        ],
        legende: 'Izmena tabele orders: dodati kolona i indeks, a ispod njih PostgreSQL skripta.',
      },
      {
        titre: 'Od šeme do Entity Frameworka',
        texte:
          'Datanuki pravi EDMX model za Entity Framework 6 sa njegovim T4 šablonima, ili EF Core kod kao dotnet ef dbcontext scaffold. Ažuriranje iz baze čuva preimenovanja napravljena u Visual Studiju.',
        puces: [
          'Funkcije i procedure kao metode konteksta',
          'Dijagram napravljen iz postojećeg EDMX-a',
          'EDMX fajlove proverava sam Entity Framework 6',
        ],
        legende:
          'Prozor Entity Framework: pravljenje EDMX-a sa tri označene funkcije i procedure i T4 šablonima Visual Studija.',
      },
    ],
  },
  loginu: {
    traduction: 'pas',
    embleme: 'Šiba detektiv koji prati trag ispod svog kariranog šešira.',
    categorie: 'Pregledač logova',
    accroche: 'Pregledač logova koji prati trag: brz, u realnom vremenu i sa više izvora.',
    description:
      'Loginu čita vaše fajlove na mestu, čak i od više gigabajta, prepoznaje njihov format i prikazuje nove redove uživo. Više izvora se spaja na jednu vremensku liniju.',
    points: [
      {
        titre: 'Zaista brz',
        texte: 'Oko 150 MB/s pri učitavanju, pretraga kroz 3 miliona redova za 0,2 s.',
      },
      {
        titre: 'U realnom vremenu',
        texte:
          'Ponovo se čitaju samo dodati bajtovi; rotacija i skraćivanje fajlova se prepoznaju, fascikle se prate.',
      },
      {
        titre: 'Prikazi sa više izvora',
        texte:
          'Fajlovi spojeni i sortirani po vremenu, filter ±5 s oko događaja, korelacija po identifikatoru.',
      },
      {
        titre: 'Prepoznati formati',
        texte:
          'log4j, Serilog, NLog, JSON, journald, IIS, Kubernetes, syslog, ERRORLOG SQL Servera…',
      },
      {
        titre: 'Filteri i formatiranje',
        texte: 'Filteri po koloni, kolone izdvojene regexom, uslovno formatiranje, obeleživači.',
      },
      {
        titre: 'Profili i tragovi',
        texte: 'Flame graph CPU profila, HAR mrežni tragovi i SQL planovi u istom prozoru.',
      },
    ],
    legendes: [
      'Dva izvora spojena na jednu vremensku liniju',
      'Detalji događaja i njegova korelacija',
    ],
    presentation: [
      'Loginu je za one koji dane provode u logovima: programere, timove za održavanje, podršku. Otvorite fajl, fasciklu ili tok primljen preko mreže i sve se odmah prikazuje, čak i fajlovi od više gigabajta. Format se prepoznaje sam, nivoi se usklađuju, a novi redovi stižu dok čitate.',
      'U svakodnevnom radu štedi žongliranje između terminala: fajlovi više servisa spajaju se na jednu vremensku liniju, zahtev se prati od servisa do servisa po svom identifikatoru, a isti prozor prikazuje OpenTelemetry tragove, CPU profile i SQL upite. Radni prostori čuvaju kartice i filtere, spremni za deljenje sa timom.',
      'Sve se dešava na vašem računaru: mehanizam u Rustu, doteran interfejs, svetle, tamne i teme visokog kontrasta, prečice prilagođene svakom sistemu. AI asistenti su opcioni i podrazumevano isključeni. A kada tim više voli pregledač, Loginu server objavljuje isti interfejs na zajedničkoj mašini.',
    ],
    fonctions: [
      {
        titre: 'Filtriranje, grupisanje, obeleživači',
        texte:
          'Filteri po koloni, pretraga celog teksta ili regexom sa isticanjem, grupisanje po loggeru, izvoru ili nivou: milioni redova svode se na suštinu, a obeleživači, postavljeni kao tačke prekida, vode vas nazad do njih.',
        puces: [
          'Usklađeni nivoi: INFO, Information i info zajedno',
          'Kolone izdvojene regexom, uslovno formatiranje',
          'Obojeni obeleživači s beleškama, sačuvani u radnom prostoru',
        ],
        legende:
          'Logovi grupisani po loggeru, istaknuta pretraga „user=“ i tri obeleživača na panelu Obeleživači.',
      },
      {
        titre: 'Praćenje zahteva',
        texte:
          'Loginu povezuje događaje iz više fajlova i servisa preko njihovog identifikatora korelacije. Uz OpenTelemetry, panel Trag razvija kaskadu zahteva: ugnežđeni spanovi na vremenskoj liniji, logovi na svom trenutku, istaknuta kritična putanja.',
        puces: [
          '„Prati ovaj identifikator“ filtrira sve izvore',
          'Tragovi i logovi primljeni preko OTLP/HTTP, tok po servisu',
          'Zumiranje, detalji pri prelasku mišem, klik vodi do reda',
        ],
        legende:
          'Panel Trag prikazuje kaskadu zahteva GET api/cart: tri SQL upita na vremenskoj liniji, kritična putanja uokvirena.',
      },
      {
        titre: 'Gde odlazi vreme',
        texte:
          'Panel Profil sabira spanove izabranog perioda, ili stekove CPU profila, u flame graph i stablo poziva. .NET profajler uživo se kači na aplikaciju bez njenog ponovnog pokretanja i bez administratorskih prava.',
        puces: [
          'Prepoznati speedscope, Chrome trace i .cpuprofile profili',
          'Ukupno vreme, sopstveno vreme i broj poziva',
          'Endpointi: prosek, p50, p95 i stopa grešaka',
        ],
        legende:
          'Flame graph demo CPU profila: kontroleri, servisi i SQL pozivi jednog API-ja, širina srazmerna vremenu.',
      },
      {
        titre: 'Od loga do baze',
        texte:
          'SQL upit pronađen u logu, ili poslat iz Entity Frameworka bez izmene aplikacije, prikazuje se formatiran i obojen. Loginu ga izvršava na SQL Serveru, PostgreSQL-u ili Oracleu, sa unapred popunjenim parametrima, i prikazuje njegov plan izvršavanja.',
        puces: [
          'Izmene se podrazumevano poništavaju (ROLLBACK)',
          'Procenjeni ili stvarni plan, najskuplja operacija označena',
          'Datanuki konekcije ponuđene, bez ponovnog unosa',
        ],
        legende:
          'Dijalog za izvršavanje: upit i parametar preuzeti iz loga, stvarni PostgreSQL plan, najskuplja operacija označena plamenom.',
      },
      {
        titre: 'Opcioni AI asistenti',
        texte:
          'Podrazumevano isključeni, AI asistenti objašnjavaju događaj, pretvaraju zahtev na prirodnom jeziku u proverene filtere i analiziraju greške jednog prikaza: rezime, hronologija, verovatan uzrok, smernice, pa vaša pitanja.',
        puces: [
          'Claude, ChatGPT, Gemini, Copilot ili lokalni model',
          'Tajne podrazumevano maskirane pre slanja',
          'API ključevi u sistemskom privesku ključeva',
        ],
        legende:
          'Panel AI analiza sažima greške i upozorenja filtriranog prikaza (demo odgovor, bez dobavljača).',
      },
    ],
  },
  makeneko: {
    traduction: 'mačka',
    embleme: 'Maneki-neko, mačka koja donosi sreću, sa zlatnim zvoncem.',
    categorie: 'Automatizacija buildova',
    accroche: 'Automatizacija buildova u duhu Visual Build Pro-a, sa komandnom linijom za CI.',
    description:
      'Makeneko opisuje build kao stablo koraka, ili dijagram, sa makroima, uslovima i granama. Isti projekat radi u aplikaciji i u Jenkinsu, Bamboou ili Azure DevOps-u.',
    points: [
      {
        titre: 'Stablo ili dijagram',
        texte:
          'Uslovi, grane „Onda” i „Inače”, podrutine, petlje i koraci čišćenja koji se uvek izvršavaju.',
      },
      {
        titre: 'Paralelno',
        texte: 'Testovi, CodeQL i SonarQube uporedo, ili u pozadini do koraka „Čekaj”.',
      },
      {
        titre: 'Akcije za ceo ciklus',
        texte:
          'MSBuild, Visual Studio, .NET testovi, Git, SVN, NuGet, npm, Docker, SQL Server, potpisivanje koda…',
      },
      {
        titre: 'Raspoređivanje',
        texte: 'PsExec, WinRM, SSH, Web Deploy, Windows servisi, Robocopy, FTP i SFTP.',
      },
      {
        titre: 'Zaštićene tajne',
        texte:
          'Šifrovani trezor, Keeper, 1Password, Azure Key Vault ili AWS; nijedna tajna vrednost u logu.',
      },
      {
        titre: 'Kontinuirana integracija',
        texte:
          'Komandna linija, uvoz Visual Build Pro projekata i migracija u nativne pipeline-ove.',
      },
    ],
    legendes: [
      'Stablo koraka i build u toku',
      'Isti build kao dijagram',
      'Koraci koji se izvršavaju paralelno',
    ],
    presentation: [
      'Makeneko je namenjen onima koji prave desktop softver i žele čitljiv build: kompajliranje, testiranje, analiza, pakovanje pa raspoređivanje, korak po korak. Svaki korak ima ime, uslov i ponašanje u slučaju greške; na prvi pogled se vidi šta će se desiti, i šta se već desilo.',
      'Svakodnevno se pokreće ceo projekat ili njegov deo, proverava se pre pokretanja, izlaz se prati uživo, a kada neki korak zapne, postavi se tačka prekida da bi se bolje pogledao. Koraci čišćenja se uvek izvršavaju, a svaki build ostavlja svoj log.',
      'Duh je ostao onaj iz Visual Build Pro-a, čiji se .bld projekti otvaraju direktno, ali na Windowsu, macOS-u i Linuxu, sa Rust jezgrom koje dele aplikacija i komandna linija: build pokrenut na vašem računaru isti je onaj koji radi u Jenkinsu, Bamboou ili Azure DevOps-u.',
    ],
    fonctions: [
      {
        titre: 'Debager za build',
        texte:
          'Kao u Visual Studiju, tačka prekida pauzira build pre koraka, čak i pre provere njegovog uslova. Zatim se ide korak po korak, uz ulazak u grupu, podrutinu ili ugnežđeni projekat kada zatreba.',
        puces: [
          'Stek poziva do tekućeg koraka',
          'Praćenje: vidljivi makroi, promenjene vrednosti crvenom',
          'Tajne uvek skrivene, čak i u pauzi',
        ],
        legende:
          'Build pauziran na tački prekida unutar petlje: strelica na koraku „Comparer” i kartica Praćenje, gde su makroi promenjeni od prethodne pauze prikazani crvenom.',
      },
      {
        titre: 'Makroi svuda',
        texte:
          'Vrednost koja se menja piše se jednom, kao %NAZIV%, u bilo kom polju, a njena razvijena vrednost je stalno pred očima. Dugme % otvara birač koji traži po nazivu ili vrednosti, opseg po opseg.',
        puces: [
          'Pet opsega, od privremenih do sistemskih makroa',
          'Kategorije preuzete iz Visual Build Pro-a',
          'Izrazi $[ … ]: datumi, računanje, JSONPath',
        ],
        legende:
          'Kartica Makroi projekta uvezenog iz Visual Build Pro-a: makroi raspoređeni po kategorijama, prazna tajna koju treba uneti, izraz $[ split(…) ] i efektivne vrednosti.',
      },
      {
        titre: 'Provera pre builda',
        texte:
          'Bez ikakvog izvršavanja, provera pronalazi neispravne identifikatore, nazive makroa i uslove, podrutine koje ne postoje, zatim makroe koje niko ne obezbeđuje i prazne tajne. Sve se prikazuje u panelu Problemi.',
        puces: [
          'Greške kompajlera navedene jednom, uz svoj korak',
          'Napomene uvoza za štikliranje tokom ispravki',
          'Preduslovi: programi, Windows, dostupne mašine',
        ],
        legende:
          'Panel Problemi posle provere: prazna tajna koju treba uneti i napomene iz uvoza Visual Build Pro projekta, spremne za štikliranje.',
      },
      {
        titre: 'OpenAPI pozivi',
        texte:
          'Korak „Poziv API-ja” čita OpenAPI dokumentaciju REST API-ja, uključujući GitHubov, i nudi njegove operacije u listi, sa parametrima. JSON odgovori zatim pune makroe, uslove i petlje.',
        puces: [
          'Token, Basic ili API ključ, iz tajnog makroa',
          'Sledeće stranice spojene, čekanje na ograničenje brzine',
          'Vrednosti izdvojene JSONPath-om, poređenje JSON-a',
        ],
        legende:
          'Korak „Poziv API-ja” iz primera za GitHub: pretraga „repos/” među dokumentovanim operacijama, uz metod i kratak opis svake.',
      },
      {
        titre: 'Ka nativnim pipeline-ovima',
        texte:
          'Projekat postaje Azure DevOps pipeline ili GitHub Actions workflow: svaki korak postaje nativni zadatak kad god je moguće, inače PowerShell skripta, a u krajnjem slučaju poziv Makeneka na agentu.',
        puces: [
          'Izveštaj: nativni, skripte, za doradu, namenski server',
          'VBScript preveden u čitljiv PowerShell',
          'Ceo folder .bld fajlova odjednom',
        ],
        legende:
          'Asistent za migraciju na Azure DevOps: agenti izabrani na osnovu analize i izveštaj koji razvrstava svaki korak i preporučuje namenski server.',
      },
    ],
  },
  snapitachi: {
    traduction: 'lasica',
    embleme: 'Itachi koji iskače iz selekcije u toku, šapama oslonjen na okvir.',
    categorie: 'Snimanje ekrana',
    accroche: 'Napredno snimanje ekrana, brzo i elegantno: laka alternativa SnagIt-u.',
    description:
      'Snapitachi teži trenutnom snimanju, potpunom uređivaču anotacija i biblioteci sa pretragom, bez ikakvog slanja u oblak. Razvoj prve verzije je u toku.',
    points: [
      {
        titre: 'Za tren oka',
        texte: 'Manje od 150 ms od prečice do selekcije, snimak odmah u međuspremniku.',
      },
      {
        titre: 'Svi režimi',
        texte:
          'Ceo ekran, oblast, prozor, odloženo ili ponovljeno snimanje, više ekrana sa različitim DPI.',
      },
      {
        titre: 'Precizno do piksela',
        texte: 'Lupa, dimenzije uživo, pipeta i privlačenje uz prozore.',
      },
      {
        titre: 'Uređivač anotacija',
        texte: 'Strelice, oblici, tekst, numerisani koraci, marker, isecanje i zamućivanje.',
      },
      {
        titre: 'Biblioteka',
        texte:
          'Svi vaši snimci indeksirani, sa sličicama i pretragom po aplikaciji, naslovu i datumu.',
      },
      {
        titre: 'Ništa ne izlazi',
        texte: 'Aplikacija ne šalje nijedan mrežni zahtev: vaši snimci ostaju kod vas.',
      },
    ],
    legendes: [],
    presentation: [
      'Snapitachi je namenjen onima koji ceo dan snimaju ekran: za tiket, dokumentaciju, uputstvo ili pregled makete. Cilj njegove prve verzije staje u jednu rečenicu: jedna prečica, precizna selekcija, i slika je već u međuspremniku, spremna da je nalepite gde god vam treba.',
      'Zatim je sve zamišljeno da ostane nadohvat ruke: uređivač za strelice, numerisanje ili zamućivanje onoga što treba, i biblioteka koja čuva svaki snimak zajedno sa aplikacijom i prozorom iz kog potiče. Snimci će biti obični fajlovi, u fascikli po vašem izboru, nikada u zatvorenom formatu.',
      'Snapitachi je u razvoju, u duhu celog paketa: pre svega brz, uvek lokalan. Zamišljen je da diskretno čeka u sistemskoj traci, bez trošenja procesora u mirovanju i bez ijednog mrežnog zahteva. Windows, macOS i Linux X11 ciljani su u potpunosti; za Wayland je predviđen jednostavniji režim.',
    ],
    fonctions: [
      {
        titre: 'Od prečice do međuspremnika',
        texte:
          'Prozori za selekciju biće pripremljeni unapred: prva verzija cilja manje od 150 ms između prečice i selekcije, a zatim manje od 50 ms da snimljena oblast stigne u međuspremnik.',
        puces: [
          'Selekcija unapred učitana na svakom ekranu',
          'Po režimu: kopiranje, čuvanje ili uređivač',
          'Trajanje svakog koraka u naprednim podešavanjima',
        ],
        legende: '',
      },
      {
        titre: 'Selekcija do piksela',
        texte:
          'Predviđeno za prvu verziju: na zamrznutom ekranu oblast se crta, pomera i podešava do piksela strelicama na tastaturi, uz pomoć lupe, dimenzija uživo i privlačenja uz ivice prozora.',
        puces: [
          'Pipeta: boja u HEX, RGB ili HSL',
          'Režim prozora: prelazak mišem, pa klik',
          'Selekcija koja se proteže preko više ekrana',
        ],
        legende: '',
      },
      {
        titre: 'Anotacije bez oštećenja',
        texte:
          'Predviđeni uređivač čuva originalnu sliku netaknutom i anotacije beleži odvojeno: snimak ćete moći da otvorite i danima kasnije, da pomerite strelicu ili ispravite tekst, pre izvoza konačne slike.',
        puces: [
          'Numerisani koraci, automatski prenumerisani',
          'Zamućivanje i pikselizacija trajni pri izvozu',
          'Izvoz u fajl ili u međuspremnik',
        ],
        legende: '',
      },
      {
        titre: 'Uredno složeni snimci',
        texte:
          'U prvoj verziji svaki snimak biće pravi fajl, nazvan po vašem šablonu, uz aplikaciju, naslov prozora i datum. Lokalni indeks, koji se uvek može ponovo izgraditi, pronaći će ga posle nekoliko otkucanih slova.',
        puces: [
          'Šablon imena: datum, aplikacija, naslov, brojač',
          'Metapodaci upisani i u sam PNG fajl',
          'Pretraga celog teksta, sortiranje i filteri',
        ],
        legende: '',
      },
      {
        titre: 'Uvek nadohvat ruke',
        texte:
          'Snapitachi je zamišljen da čeka u sistemskoj traci, bez otvorenog prozora: globalna prečica za svaki režim, odloženo snimanje sa odbrojavanjem i komandna linija za skripte.',
        puces: [
          'Zatvaranje prozora ga samo skriva',
          'Pokretanje sa sistemom, odmah skriven',
          'Wayland: osnovni režim preko portala',
        ],
        legende: '',
      },
    ],
  },
  galerisu: {
    traduction: 'veverica',
    embleme: 'Veverica koja skuplja i čuva svoje blago, sa fotografijom u šapama.',
    categorie: 'Upravljanje fotografijama',
    accroche: 'Lokalni menadžer fotografija: vaša fototeka sređena, pronađena, zaštićena.',
    description:
      'Galerisu uvozi, razvrstava i pronalazi vaše fotografije, otkriva duplikate i šifruje osetljive slike. Njegova PostgreSQL baza je ugrađena: ništa ne treba instalirati, a prenosiva verzija staje na USB fleš.',
    points: [
      {
        titre: 'Uvoz i skeniranje',
        texte: 'Prevlačenje ili rekurzivno skeniranje fascikle, obrada u pozadini, WebP sličice.',
      },
      {
        titre: 'Duplikati i slične slike',
        texte: 'Tačni duplikati i vizuelno slične slike, pronađeni i grupisani.',
      },
      {
        titre: 'Automatska pravila',
        texte:
          'Albumi, osobe, tagovi ili ocene dodeljeni prema imenu fajla, uz pregled pre primene.',
      },
      {
        titre: 'Osobe, albumi, mesta',
        texte:
          'Nadimci i portreti, albumi, obojeni tagovi, sajtovi i geografske pozicije, ocene i omiljene.',
      },
      {
        titre: 'Šifrovanje i privatnost',
        texte: 'Šifrovane osetljive slike, privatna galerija i režim privatnosti jednim klikom.',
      },
      {
        titre: 'Ništa za instaliranje',
        texte:
          'Ugrađeni PostgreSQL, prenosiva verzija: podešavanja, slike i baza u jednoj fascikli.',
      },
    ],
    legendes: [],
    presentation: [
      'Galerisu je za one čije se fotografije gomilaju u beskrajnim fasciklama: porodične uspomene, arhive, slike skupljane godinama. Okuplja ih u jednu fototeku, razvrstava po osobama, albumima i tagovima, i pomaže vam da pronađete onu koju tražite bez preturanja po disku.',
      'Razvrstavanje ide gotovo samo od sebe: pravila čitaju imena fajlova već pri uvozu, duplikati se otkrivaju, a kopije spajaju bez gubitka podataka. Osetljive slike postaju privatne i nestaju sa ekrana jednim klikom, pa fotografije možete da pregledate bez straha od pogleda preko ramena.',
      'Sve ostaje kod vas: PostgreSQL baza dolazi sa aplikacijom i pokreće se zajedno s njom, bez servera za instaliranje. Prenosiva verzija nosi slike, bazu i podešavanja u jednoj fascikli. AI funkcije postoje, ali ostaju isključene dok ih ne uključite, a može ih pokretati i lokalni model.',
    ],
    fonctions: [
      {
        titre: 'Uvoz bez čekanja',
        texte:
          'Prevucite slike ili izaberite fasciklu: Galerisu je prolazi celu, zajedno sa podfasciklama, u pozadini, i pušta vas da u međuvremenu radite. Svaka fotografija dobija WebP sličicu i odmah prolazi kroz vaša automatska pravila.',
        puces: [
          'Napredak se prati, uvoz se uvek može otkazati',
          'Fajlovi koji već postoje preskaču se pri uvozu',
          'JPEG, PNG, GIF, WebP, BMP i TIFF',
        ],
        legende: '',
      },
      {
        titre: 'Duplikati razotkriveni',
        texte:
          'Galerisu pronalazi tačne kopije, a zatim grupiše vizuelno slične slike pomoću perceptivnog otiska. Pri spajanju birate verziju koju čuvate: ona preuzima osobe, albume i tagove obrisanih kopija.',
        puces: [
          'Prag sličnosti podešava se klizačem',
          'Lažni pogoci ostaju ignorisani i kasnije',
          'Označeni su i duplikati osoba',
        ],
        legende: '',
      },
      {
        titre: 'Pravila koja razvrstavaju',
        texte:
          'Pravilo povezuje obrazac imena fajla sa radnjama: album, osoba, tag, sajt, ocena, omiljeno ili privatna slika. Primenjuje se pri svakom uvozu, ili jednim klikom na postojeće fotografije, posle pregleda onoga što će se promeniti.',
        puces: [
          'Sadrži, počinje sa, završava se sa ili regularni izraz',
          'Prikaz Fajlovi: pravila koja ciljaju svaki fajl',
          'Opcioni AI: jedna rečenica, nacrt pravila',
        ],
        legende: '',
      },
      {
        titre: 'Pronađite svaku fotografiju',
        texte:
          'Galerija se filtrira po osobi, albumu, tagu, sajtu, poziciji ili oceni i glatko se pomera zahvaljujući virtuelizovanim mrežama, čak i u ogromnoj fototeci. Pregledač preko celog ekrana zumira i prelazi sa fotografije na fotografiju tastaturom.',
        puces: [
          'Osobe sa nadimcima, portretom i povezanim albumima',
          'Višestruki izbor: tagovi, albumi, osobe odjednom',
          'Nasumična galerija za ponovno otkrivanje fotografija',
        ],
        legende: '',
      },
      {
        titre: 'Privatne slike, daleko od pogleda',
        texte:
          'Slika označena kao privatna šifruje se na disku, i original i sličica, vašim ključem za šifrovanje. Privatne slike ostaju skrivene dok ih ne otključate: svakodnevna diskrecija, a ne sef.',
        puces: [
          'Privatna galerija, odvojena od ostalih',
          'Jedan klik ponovo sve skriva',
          'Nikada se ne šalju AI funkcijama',
        ],
        legende: '',
      },
    ],
  },
  kodama: {
    traduction: 'duh drveća',
    embleme: 'Izdanak sa dva lista iz kog se šire talasi eha.',
    categorie: 'API klijent',
    accroche:
      'Pozovi. Eho odgovara. Lokalni API klijent: alternativa za Postman, Insomnia i Bruno.',
    description:
      'Kodama šalje vaše REST i GraphQL zahteve i proverava odgovore, bez naloga, bez sinhronizacije u oblaku i bez telemetrije. Razvoj prve verzije je u toku.',
    points: [
      {
        titre: 'Bez naloga i oblaka',
        texte:
          'Sve ostaje na vašem računaru: bez registracije, bez sinhronizacije, bez telemetrije.',
      },
      {
        titre: 'Kolekcije u fajlovima',
        texte:
          'Jedan čitljiv YAML fajl po zahtevu, spreman za Git; tajne ostaju u sistemskom privesku ključeva.',
      },
      {
        titre: 'REST i GraphQL',
        texte:
          'Promenljive sa opsezima, okruženja i provere bez koda; JavaScript skripte planirane za 0.3.',
      },
      {
        titre: 'Kampanje testova',
        texte:
          'Kolekcija ili fascikla ponovljena jednom ili više puta, sa CSV ili JSON skupom podataka, uz praćenje uživo.',
      },
      {
        titre: 'Staze',
        texte: 'Nizovi zahteva nacrtani kao dijagram i izvršavani korak po korak.',
      },
      {
        titre: 'Iz komandne linije',
        texte: 'Komanda kodama za kontinuiranu integraciju: izlazni kodovi i JUnit izveštaj.',
      },
    ],
    legendes: [],
    presentation: [
      'Kodama je namenjena programerima i testerima koji ceo dan pozivaju API-je i žele da njihovi zahtevi ostanu kod njih. Nema naloga, nema timskog prostora u oblaku: kolekcija je obična fascikla, a svaki zahtev mali YAML fajl koji Git čuva u verzijama i koji se lako čita u pregledu koda.',
      'U svakodnevnom radu sastavite zahtev, pošaljete ga i eho se odmah vraća: list obojen prema statusu, trajanje i telo koje ostaje čitljivo čak i kada je ogromno. Zatim idete dalje: provere bez koda, kampanje ponovljene nad skupom podataka, Staze nacrtane kao dijagram i ista kolekcija u kontinuiranoj integraciji.',
      'Kodama je još u razvoju: osnova verzije 0.1 je završena, a rad na verziji 1.0 napreduje. AI pomoćnici, isključeni po podrazumevanoj vrednosti, objašnjavaju grešku ili predlažu provere, a vrednosti tajnih promenljivih ostaju im sakrivene. Izvršavanje JavaScript skripti i GraphQL introspekcija planirani su za 0.3.',
    ],
    fonctions: [
      {
        titre: 'Staze sa tačkama prekida',
        texte:
          'Staza povezuje zahteve: korak preuzima token koji je primio prethodni, bira granu ili prolazi kroz listu. Sastavlja se kao dijagram, a zatim pregleda korak po korak, uključujući tačke prekida.',
        puces: [
          'Uslovi, petlje, pauze, dnevnik i podstaze',
          'Stek i promenljive uživo tokom pauze',
          'Čitljiv .trail.yml fajl, pokreće se i iz CLI-ja',
        ],
        legende:
          'Staza „Inscription d’un administrateur” posle izvršavanja: devet uspešnih koraka i pregled koraka detail.',
      },
      {
        titre: 'Sačuvane i upoređene kampanje',
        texte:
          'Ponovo pokrenite fascikle ili zahteve, jednom za svaki red CSV ili JSON fajla. Kampanja se čuva uz kolekciju, a svako pokretanje se poredi sa prethodnim: novi neuspesi, zahtevi koji usporavaju.',
        puces: [
          'Fajl .campaign.yml u verzijama uz kolekciju',
          'Samostalni HTML i JUnit izveštaji',
          'Ista kampanja na komandnoj liniji',
        ],
        legende:
          'Dva pokretanja kampanje „Recette des utilisateurs” upoređena: uspesi, neuspesi, trajanje i nestala slanja.',
      },
      {
        titre: 'Testovi bez pisanja koda',
        texte:
          'Svaki zahtev nosi svoje provere: status, trajanje, zaglavlje, JSONPath polje ili JSON šemu. Proveravaju se pri svakom slanju, a vrednosti preuzete iz odgovora koriste sledeći zahtevi, kao token za prijavu.',
        puces: [
          'Jednako, sadrži, regularni izraz, dužina, tip…',
          'JSON šema: svako odstupanje sa svojom putanjom',
          'Token preuzet iz odgovora, ostaje sakriven',
        ],
        legende:
          '„Créer un utilisateur”: tri uspešne provere, uključujući JSON šemu, i identifikator preuzet iz odgovora.',
      },
      {
        titre: 'Pregledač za ogromne odgovore',
        texte:
          'Čak i odgovor od nekoliko megabajta ostaje gladak: crtaju se samo vidljivi redovi. JSONPath filter zadržava samo korisne vrednosti, a hronologija razlaže DNS, povezivanje, TLS i čekanje servera.',
        puces: [
          'Pretraga, skupljanje blokova, kopiranje putanje vrednosti',
          'Pregled HTML stranica i slika',
          'Primljeni kolačići i zahtev koji je zaista poslat',
        ],
        legende:
          'Odgovor od 20.000 artikala filtriran izrazom $.items[*].name: pronađeno 20.000 vrednosti, prikazanih u istom pregledaču.',
      },
      {
        titre: 'Uvoz, izvoz i dokumentacija',
        texte:
          'Postman, Insomnia ili Bruno kolekcija, OpenAPI definicija ili HAR snimak postaju Kodama fajlovi, uz izveštaj o onome što još treba uraditi. Nijedna tajna se ne upisuje kao običan tekst.',
        puces: [
          'Izvoz u OpenAPI i samostalna HTML dokumentacija',
          'Primeri koda: cURL, C#, Python, Go…',
          'Kolekcija ažurirana iz svoje OpenAPI definicije',
        ],
        legende:
          'Izveštaj o uvozu Postman kolekcije: tajne za unos, OAuth2 još nije podržan, skripte sačuvane.',
      },
    ],
  },
  kagiryu: {
    traduction: 'zmaj',
    embleme:
      'Ključ (kagi) čija je glava oko zmaja, sa rogovima povijenim unazad i krljuštima duž stabla.',
    categorie: 'Menadžer lozinki',
    accroche: 'Vaše tajne pod zmajevom stražom. Lokalni menadžer lozinki, bez naloga i bez oblaka.',
    description:
      'Kagiryu čuva lozinke, tajne i zaštićene beleške u šifrovanom sefu koji ostaje na vašem računaru: bez naloga, bez sinhronizacije u oblaku i bez telemetrije. Razvoj prve verzije je u toku.',
    points: [
      {
        titre: 'Bez naloga i oblaka',
        texte:
          'Jedan fajl sefa na vašem računaru: bez registracije, bez sinhronizacije, bez telemetrije.',
      },
      {
        titre: 'Autentifikovano šifrovanje',
        texte:
          'Ključ izveden iz glavne lozinke pomoću Argon2id, sef šifrovan i autentifikovan pomoću XChaCha20-Poly1305.',
      },
      {
        titre: 'Automatsko zaključavanje',
        texte:
          'Sef se zaključava posle perioda neaktivnosti, kada se ekran zaključa i pri prelasku u stanje spavanja.',
      },
      {
        titre: 'Sedam vrsta stavki',
        texte:
          'Prijave, zaštićene beleške, kartice, identiteti, SSH ključevi, API pristupni podaci i licence; prilagođena polja, fascikle, oznake, omiljene stavke i korpa.',
      },
      {
        titre: 'Generator',
        texte:
          'Lozinke i pristupne fraze generisane na zahtev; kopija se sama briše iz međuspremnika.',
      },
      {
        titre: 'Pristupačnost',
        texte:
          'Teme visokog kontrasta, jasno vidljiv fokus, smanjeno kretanje i podesiva veličina teksta; na francuskom, engleskom i srpskom.',
      },
    ],
    legendes: [],
    presentation: [
      'Kagiryu je namenjen onima koji žele da lozinke čuvaju kod sebe, bez pretplate i bez servera kojem moraju da veruju. Sef je običan fajl, šifrovan i autentifikovan: glavna lozinka nikada ne napušta vaš računar, a bez nje fajl ostaje nečitljiv.',
      'U svakodnevnom radu sve ide preko tastature: trenutna pretraga, paleta komandi i tri okna koja se mogu proširiti ili skupiti. Lozinku ili jednokratni kod kopirate jednim potezom, a međuspremnik se ubrzo sam očisti.',
      'Kagiryu je još u razvoju: verzija 0.2 objediniće sve što je potrebno za svakodnevnu upotrebu. Tajne ostaju u Rust jezgru, a interfejs dobija vrednost samo kada je otkrijete. Biometrija, provera zdravlja lozinki, prilozi, passkey ključevi, proširenje za pregledač i sinhronizacija dolaze kasnije.',
    ],
    fonctions: [
      {
        titre: 'Sve sa tastature',
        texte:
          'Pretraga reaguje od prvog slova, a paleta komandi pokreće bilo koju radnju bez napuštanja tastature. Fascikle i oznake u jednom oknu, lista u drugom, stavka u trećem: svako okno se može proširiti ili skupiti.',
        puces: ['Trenutna pretraga', 'Paleta komandi', 'Potpuna navigacija tastaturom'],
        legende: '',
      },
      {
        titre: 'Ugrađeni jednokratni kodovi',
        texte:
          'Dodajte TOTP kod stavci preko njene otpauth:// adrese ili slike njenog QR koda: Kagiryu prikazuje kod i preostalo vreme i kopira ga jednim potezom.',
        puces: [
          'Adresa otpauth:// ili slika QR koda',
          'Odbrojavanje do sledećeg koda',
          'Kopija se automatski briše iz međuspremnika',
        ],
        legende: '',
      },
      {
        titre: 'Međuspremnik pod kontrolom',
        texte:
          'Kopiranje se obavlja u Rust jezgru: tajna ne prolazi kroz interfejs, a međuspremnik se briše posle zadatog vremena. Lozinka se prikazuje samo kada to zatražite.',
        puces: [
          'Automatsko brisanje međuspremnika',
          'Tajna se prikazuje samo na zahtev',
          'Generator lozinki i pristupnih fraza',
        ],
        legende: '',
      },
      {
        titre: 'Prelazak sa drugog menadžera',
        texte:
          'Uvezite JSON izvoz iz Bitwardena ili CSV fajl iz pregledača i nastavite sa svojim stavkama. Za rezervnu kopiju ili prelazak na drugi računar, šifrovani izvoz nosi ceo sef.',
        puces: [
          'Bitwarden (JSON), pregledači i opšti CSV',
          'Šifrovani izvoz, spreman za ponovni uvoz',
          'Izvoz u čistom tekstu, uz upozorenje',
        ],
        legende: '',
      },
      {
        titre: 'Rezervne kopije i rotacija ključeva',
        texte:
          'Kagiryu čuva šifrovane rezervne kopije vašeg sefa i ume da obnovi svoje ključeve za šifrovanje. Manifest sefa je autentifikovan: svaka izmena fajla se otkriva.',
        puces: [
          'Šifrovane rezervne kopije kojima upravlja aplikacija',
          'Rotacija ključeva sefa',
          'Autentifikovan manifest',
        ],
        legende: '',
      },
    ],
  },
};
