(function () {
  const T = {
    en: {
      "nav.apps": "Apps",
      "nav.nuggets": "Tips",
      "nav.installer": "Installer",
      "nav.status": "Status",
      "nav.github": "GitHub",
      "theme.toDark": "Dark mode",
      "theme.toLight": "Light mode",
      "lang.toggle": "Dansk",
      "hero.eyebrow": "Native Windows, written in Rust",
      "hero.title": "Small Windows apps that start fast and stay out of your way.",
      "hero.lead": "Windows Lite Apps is a set of nine focused tools for everyday work: notes, pictures, screenshots, a calculator, a clock and a task manager. Each one is a native Win32 program. No Electron, no web view, no account, no telemetry.",
      "hero.cta1": "Get the installers",
      "hero.cta2": "Read the source",
      "hero.fine": "Windows 10 and 11, x64 and ARM64. Per-user install, no administrator rights.",
      "hero.caption": "Time, with focus sessions, daily goals and a task list.",
      "intro.title": "Why this exists",
      "intro.p1": "I wanted the everyday Windows tools to feel quick and quiet again. Many of them are fine, but they carry a lot of weight for simple jobs. So I wrote my own versions from scratch, directly against the Win32 API, and kept the scope small on purpose.",
      "intro.p2": "Nothing is wrapped in a browser engine, and nothing runs in the background. The apps are event-driven: they sleep until you touch them. Your files, notes and settings stay on your PC.",
      "apps.title": "The nine apps",
      "apps.lead": "Each installer includes the nine apps for its own Windows edition. Notepad and Task Manager come in a Windows 10 and a Windows 11 style.",
      "app.notepad": "Tabs, separate windows, session restore and find and replace. Opens and saves UTF-8, UTF-8 BOM, UTF-16 and Windows-1252. Has Markdown source tools for headings, lists, links and tables.",
      "app.calc": "Standard, scientific, graphing, programmer and date modes. Thirteen unit converter categories, calculation history and memory functions.",
      "app.paint": "A Paint-style ribbon with layers, a wide set of drawing tools and 21 shapes. Reads and writes PNG, JPEG, BMP, GIF, TIFF, WebP and ICO, and has its own layered project format.",
      "app.photo": "Browse folders and view pictures with the Windows codecs you already have. Crop, straighten, adjust and apply filters. Saves a copy, so your original file stays untouched.",
      "app.snip": "Rectangle, window, full-desktop and freeform captures, a simple annotation editor, and short screen recordings to MP4. Can read text from a selected area with the local Windows OCR engine.",
      "app.sticky": "Independent note windows with formatting, images and a searchable list. Notes live in a local file. Closing a note hides it; it does not delete it.",
      "app.time": "Focus sessions with streaks, several timers, repeating alarms, a stopwatch with laps and a world clock. Works offline, with a built-in list of cities.",
      "app.tm": "Processes, performance charts, startup apps, users and services. Before it acts on a process, it checks the PID and creation time on the same handle, and it protects critical processes and itself.",
      "app.fe": "Tabs, back and forward navigation, quick access and a gallery of your pictures. Uses the native Windows Shell view for file operations. It does not replace Windows Explorer.",
      "tag.win": "Windows 10 & 11 editions",
      "tag.both": "Windows 10 & 11",
      "nuggets.title": "Small things worth knowing",
      "nuggets.lead": "A few details I am proud of, and a few that are easy to miss.",
      "n1.t": "Programmer mode in Calculator.",
      "n1.d": "It works with unsigned 64-bit numbers, shows HEX, DEC, OCT and BIN side by side, and supports bitwise operations and shifts.",
      "n2.t": "Encodings that just work.",
      "n2.d": "Notepad Lite keeps your line endings as they are, whether CRLF, LF or CR, and reads UTF-16 as well as Windows-1252.",
      "n3.t": "Your original photo is safe.",
      "n3.d": "Photo Viewer Lite never overwrites the source file. Crops and edits are saved as a new copy at the resolution you pick.",
      "n4.t": "Text from a screenshot, offline.",
      "n4.d": "Snipping Tool Lite uses the OCR engine that is already in Windows. Nothing is uploaded. You need an installed OCR language pack for it to work.",
      "n5.t": "Task Manager checks before it acts.",
      "n5.d": "A process is only ended if its PID and creation time still match the handle it opened, so a reused PID cannot catch it out.",
      "n6.t": "Closing a sticky note is not deleting it.",
      "n6.d": "The note is hidden and stays in the list, where you can search for it again.",
      "n7.t": "Focus sessions with streaks.",
      "n7.d": "Time keeps your daily goal, your streak and a small task checklist, and you can set the work and break intervals yourself.",
      "n8.t": "Markdown without the preview.",
      "n8.d": "Notepad Lite's Markdown tools insert headings, lists, emphasis, links and tables into the source text. It is not a rendered preview.",
      "n9.t": "Optional replacement of built-in apps.",
      "n9.d": "The installer can make old shortcuts to notepad.exe, taskmgr.exe or mspaint.exe open the Lite app instead. It is off by default, per user, and you can turn it off again at any time.",
      "n10.t": "No network calls from the apps.",
      "n10.d": "The apps make no requests at runtime. Only the installer contacts GitHub, and only to fetch the source code, unless you skip it.",
      "inst.title": "One installer per Windows edition",
      "inst.lead": "Pick the installer that matches your PC. Each one contains only its own nine apps, built for its own processor.",
      "inst.11x64": "Windows 11 on x64 PCs",
      "inst.10x64": "Windows 10 on x64 PCs",
      "inst.11arm": "Windows 11 on ARM64 PCs",
      "inst.10arm": "Windows 10 on ARM64 PCs",
      "inst.c1": "Installs for your user only, under %LOCALAPPDATA%. No administrator rights.",
      "inst.c2": "Adds Start menu entries, optional Desktop shortcuts and an entry in Settings > Apps, so you can remove everything later.",
      "inst.c3": "Can download the newest source code from GitHub into Documents\\windows-lite-apps. Turn that off with --no-source or by unticking the box.",
      "inst.c4": "Has a window for clicking through and a command line for scripting. Run it with --help to see the options.",
      "status.title": "What has been tested, honestly",
      "status.s1": "Every app compiles, and the unit tests pass for all of them.",
      "status.s2": "The x64 installers were run end to end on Windows 10 (build 19044), including the optional replacement of built-in apps.",
      "status.s3": "The ARM64 builds are cross-compiled and checked as ARM64 binaries, but they have not yet been run on ARM64 hardware.",
      "status.s4": "The Windows 11 installer has not yet been run on a real Windows 11 machine.",
      "status.s5": "The installers and apps are not code-signed, so Windows SmartScreen may show a warning. Only run builds you trust.",
      "status.note": "If you try them on Windows 11 or on an ARM64 PC, I would be glad to hear how it went. Bug reports on GitHub are the best way to reach me.",
      "start.title": "Get started in three steps",
      "start.s1": "Download the installer that matches your Windows edition and processor from the releases page.",
      "start.s2": "Run it and tick the apps you want. Leave the source download on or turn it off, as you prefer.",
      "start.s3": "Open the apps from the Start menu. To remove them, use Settings > Apps.",
      "start.github": "Browse the code on GitHub",
      "footer.text": "Made by Simon with Rust and the Win32 API. No telemetry, no accounts.",
      "footer.github": "Source on GitHub"
    },
    da: {
      "nav.apps": "Apps",
      "nav.nuggets": "Tips",
      "nav.installer": "Installer",
      "nav.status": "Status",
      "nav.github": "GitHub",
      "theme.toDark": "Mørk tilstand",
      "theme.toLight": "Lys tilstand",
      "lang.toggle": "English",
      "hero.eyebrow": "Native Windows, skrevet i Rust",
      "hero.title": "Små Windows-apps, der starter hurtigt og holder sig ude af vejen.",
      "hero.lead": "Windows Lite Apps er ni fokuserede værktøjer til hverdagen: noter, billeder, skærmbilleder, lommeregner, ur og proceshåndtering. Hvert program er et native Win32-program. Ingen Electron, ingen webvisning, ingen konto og ingen telemetri.",
      "hero.cta1": "Hent installationsprogrammerne",
      "hero.cta2": "Læs koden",
      "hero.fine": "Windows 10 og 11, x64 og ARM64. Installation pr. bruger, ingen administratorrettigheder.",
      "hero.caption": "Time med fokussessioner, dagsmål og en opgaveliste.",
      "intro.title": "Hvorfor det findes",
      "intro.p1": "Jeg ville have, at de almindelige Windows-værktøjer igen føltes hurtige og stille. Mange af dem er fine, men de bærer en masse vægt til simple opgaver. Derfor skrev jeg mine egne versioner fra bunden, direkte mod Win32-API'et, og holdt omfanget småt med vilje.",
      "intro.p2": "Intet er pakket ind i en browsermotor, og intet kører i baggrunden. Appene er hændelsesstyrede: de sover, indtil du rører ved dem. Dine filer, noter og indstillinger bliver på din pc.",
      "apps.title": "De ni apps",
      "apps.lead": "Hvert installationsprogram indeholder de ni apps til sin egen Windows-udgave. Notepad og Proceshåndtering findes i en Windows 10- og en Windows 11-stil.",
      "app.notepad": "Faner, separate vinduer, genindlæsning af sidste session samt find og erstat. Åbner og gemmer UTF-8, UTF-8 med BOM, UTF-16 og Windows-1252. Har Markdown-værktøjer til overskrifter, lister, links og tabeller.",
      "app.calc": "Standard-, videnskabelig, graf-, programmør- og datotilstand. Tretten kategorier til enhedskonvertering, beregningshistorik og hukommelsesfunktioner.",
      "app.paint": "Et Paint-lignende bånd med lag, et stort udvalg af tegneværktøjer og 21 figurer. Læser og skriver PNG, JPEG, BMP, GIF, TIFF, WebP og ICO og har sit eget lagdelte projektformat.",
      "app.photo": "Gennemse mapper og se billeder med de Windows-codecs, du allerede har. Beskær, ret op, justér og anvend filtre. Gemmer en kopi, så din originalfil forbliver urørt.",
      "app.snip": "Udklip af rektangel, vindue, hele skrivebordet og frihånd, en enkel annoteringseditor og korte skærmoptagelser til MP4. Kan læse tekst fra et valgt område med Windows' lokale OCR-motor.",
      "app.sticky": "Uafhængige notevinduer med formatering, billeder og en søgbar liste. Noterne ligger i en lokal fil. Når du lukker en note, skjules den; den slettes ikke.",
      "app.time": "Fokussessioner med serier, flere timere, gentagne alarmer, stopur med mellemtider og et verdensur. Virker offline med en indbygget liste over byer.",
      "app.tm": "Processer, ydelsesgrafer, opstartsapps, brugere og tjenester. Før den handler på en proces, kontrollerer den PID og oprettelsestidspunkt på det samme håndtag, og den beskytter kritiske processer og sig selv.",
      "app.fe": "Faner, navigation tilbage og frem, hurtig adgang og et galleri med dine billeder. Bruger Windows' egen Shell-visning til filhandlinger. Den erstatter ikke Stifinder.",
      "tag.win": "Windows 10- og 11-udgaver",
      "tag.both": "Windows 10 og 11",
      "nuggets.title": "Små ting, det er godt at vide",
      "nuggets.lead": "Nogle detaljer, jeg er stolt af, og nogle, der er nemme at overse.",
      "n1.t": "Programmørtilstand i Lommeregner.",
      "n1.d": "Den arbejder med usignerede 64-bit-tal, viser HEX, DEC, OCT og BIN side om side og understøtter bitvise operationer og forskydninger.",
      "n2.t": "Kodninger, der bare virker.",
      "n2.d": "Notepad Lite bevarer linjeskiftene, uanset om de er CRLF, LF eller CR, og læser UTF-16 såvel som Windows-1252.",
      "n3.t": "Dit originale billede er i sikkerhed.",
      "n3.d": "Photo Viewer Lite overskriver aldrig kildefilen. Beskæringer og redigeringer gemmes som en ny kopi i den opløsning, du vælger.",
      "n4.t": "Tekst fra et skærmbillede, offline.",
      "n4.d": "Snipping Tool Lite bruger den OCR-motor, der allerede findes i Windows. Intet bliver uploadet. Du skal have en installeret OCR-sprogpakke, for at det virker.",
      "n5.t": "Proceshåndtering tjekker, før den handler.",
      "n5.d": "En proces afsluttes kun, hvis dens PID og oprettelsestidspunkt stadig passer til det håndtag, den åbnede, så en genbrugt PID ikke kan narre den.",
      "n6.t": "At lukke en sticky note er ikke at slette den.",
      "n6.d": "Noten skjules og bliver på listen, hvor du kan søge efter den igen.",
      "n7.t": "Fokussessioner med serier.",
      "n7.d": "Time holder styr på dit daglige mål, din serie og en lille opgaveliste, og du vælger selv arbejds- og pauseintervallerne.",
      "n8.t": "Markdown uden forhåndsvisning.",
      "n8.d": "Notepad Lite's Markdown-værktøjer indsætter overskrifter, lister, fremhævning, links og tabeller i kildeteksten. Der er ingen gengivet forhåndsvisning.",
      "n9.t": "Valgfri erstatning af indbyggede apps.",
      "n9.d": "Installationsprogrammet kan få gamle genveje til notepad.exe, taskmgr.exe eller mspaint.exe til at åbne Lite-appen i stedet. Det er slået fra som standard, gælder pr. bruger, og du kan slå det fra igen når som helst.",
      "n10.t": "Ingen netværkskald fra appene.",
      "n10.d": "Appene laver ingen forespørgsler, mens de kører. Kun installationsprogrammet kontakter GitHub, og kun for at hente kildekoden, medmindre du springer det over.",
      "inst.title": "Et installationsprogram pr. Windows-udgave",
      "inst.lead": "Vælg det installationsprogram, der passer til din pc. Hvert indeholder kun sine egne ni apps, bygget til sin egen processor.",
      "inst.11x64": "Windows 11 på x64-pc'er",
      "inst.10x64": "Windows 10 på x64-pc'er",
      "inst.11arm": "Windows 11 på ARM64-pc'er",
      "inst.10arm": "Windows 10 på ARM64-pc'er",
      "inst.c1": "Installerer kun for din bruger, under %LOCALAPPDATA%. Ingen administratorrettigheder.",
      "inst.c2": "Tilføjer genveje i Start-menuen, valgfri genveje på skrivebordet og en post under Indstillinger > Apps, så du senere kan fjerne alt.",
      "inst.c3": "Kan hente den nyeste kildekode fra GitHub til Dokumenter\\windows-lite-apps. Slå det fra med --no-source eller ved at fjerne fluebenet.",
      "inst.c4": "Har et vindue at klikke sig igennem og en kommandolinje til scripts. Kør den med --help for at se mulighederne.",
      "status.title": "Hvad der er testet, ærligt talt",
      "status.s1": "Alle apps kompilerer, og enhedstestene består for alle.",
      "status.s2": "x64-installationsprogrammerne er kørt fra ende til anden på Windows 10 (build 19044), inklusive den valgfri erstatning af indbyggede apps.",
      "status.s3": "ARM64-builds er krydskompileret og kontrolleret som ARM64-programmer, men de er endnu ikke kørt på ARM64-hardware.",
      "status.s4": "Windows 11-installationsprogrammet er endnu ikke kørt på en rigtig Windows 11-maskine.",
      "status.s5": "Installationsprogrammerne og appene er ikke kodesignerede, så Windows SmartScreen kan vise en advarsel. Kør kun builds, du stoler på.",
      "status.note": "Hvis du prøver dem på Windows 11 eller på en ARM64-pc, vil jeg gerne høre, hvordan det gik. Fejlrapporter på GitHub er den bedste måde at nå mig på.",
      "start.title": "Kom i gang på tre trin",
      "start.s1": "Hent det installationsprogram, der passer til din Windows-udgave og processor, fra udgivelsessiden.",
      "start.s2": "Kør det, og sæt kryds ved de apps, du vil have. Lad kildedownloaden være tændt eller slå den fra, som du foretrækker.",
      "start.s3": "Åbn appene fra Start-menuen. Vil du fjerne dem, bruger du Indstillinger > Apps.",
      "start.github": "Se koden på GitHub",
      "footer.text": "Lavet af Simon med Rust og Win32-API'et. Ingen telemetri, ingen konti.",
      "footer.github": "Kildekode på GitHub"
    }
  };

  const root = document.documentElement;
  const langButton = document.getElementById("lang-toggle");
  const themeButton = document.getElementById("theme-toggle");

  let lang = localStorage.getItem("wla-lang") || ((navigator.language || "").toLowerCase().startsWith("da") ? "da" : "en");
  let theme = localStorage.getItem("wla-theme") || (window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light");

  function t(key) {
    return (T[lang] && T[lang][key]) || T.en[key] || key;
  }

  function applyLanguage() {
    root.lang = lang;
    document.querySelectorAll("[data-i18n]").forEach(function (el) {
      el.textContent = t(el.dataset.i18n);
    });
    langButton.querySelector("span").textContent = t("lang.toggle");
    applyTheme();
    const description = document.querySelector('meta[name="description"]');
    description.content = lang === "da"
      ? "Små, native Win32-erstatninger til almindelige Windows-apps. Skrevet i Rust til Windows 10 og 11 på x64 og ARM64. Ingen Electron, ingen konti, ingen telemetri."
      : "Small, native Win32 replacements for everyday Windows apps. Written in Rust for Windows 10 and 11 on x64 and ARM64. No Electron, no accounts, no telemetry.";
    localStorage.setItem("wla-lang", lang);
  }

  function applyTheme() {
    root.dataset.theme = theme;
    themeButton.querySelector("span").textContent = theme === "dark" ? t("theme.toLight") : t("theme.toDark");
    localStorage.setItem("wla-theme", theme);
  }

  langButton.addEventListener("click", function () {
    lang = lang === "en" ? "da" : "en";
    applyLanguage();
  });

  themeButton.addEventListener("click", function () {
    theme = theme === "dark" ? "light" : "dark";
    applyTheme();
  });

  applyLanguage();
})();
