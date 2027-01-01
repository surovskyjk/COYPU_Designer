# Práce s aplikací

*[English](manual.md)*

> **Výsledky musí před použitím zkontrolovat kvalifikovaná osoba.** Program tuto kontrolu usnadňuje, ale nenahrazuje.
> [Co je prokázáno a co ne (anglicky)](verification.md)

## První kroky

1. Otevřete **Příklady**. První z nich je „Jedno kolo na kolejnici“; má kulatá čísla, takže každý krok lze sledovat z hlavy. Zvolte **Otevřít jako výpočet**.
2. Změňte v **Zadání** některé číslo. Výsledky vpravo se změní s ním.
3. Klepněte na výsledek. Pod tabulkou uvidíte postup, který k němu vede.

Chcete-li začít prázdným formulářem, zvolte **Nový** a potom, co se má počítat. Formulář řekne, co ještě chybí. Metodu ani hodnotu za vás nikdy nevybere.

**Vzhled** vpravo mezi příkazy má jazyk, motiv (světlý, papír, tmavý, kontrast, nebo podle systému) a barvu zvýraznění, tedy barvu toho, co je vybráno. Barvy varování zůstávají stejné.

## Hlavní obrazovka

- Vlevo je **strom** všech položek. Každá má výpočty ve dvou skupinách: železniční svršek (kolejnice, pražec a lože; bezstyková kolej) a železniční spodek
  (konstrukční a podkladní vrstvy). U každého výpočtu je vidět jeho stav: trojúhelník, když některá mez není dodržena, fajfka, když je spočítaný a všechny meze jsou
  dodrženy, prázdný kroužek, když je ještě co zadat, osmiúhelník, když program něco odmítl.
- Uprostřed je **řez položkou** s koly, vrstvami a plochami mezi nimi a pod ním zadání. Řez je schéma: kola a pražce stojí tam, kde jste je zadali, ale výšky nejsou
  v měřítku. Modrá čára ukazuje místo vybraného výsledku.
- Vpravo jsou výsledky s mezemi, nejprve ty, které mez mají, a postup k vybranému z nich.

**Ctrl Z** vezme změnu zpět, **Ctrl Y** ji udělá znovu; řádek dole ji pojmenuje. **Ctrl K** vede do pole příkazů: napište část názvu a najdete příkaz, pole zadání, výsledek nebo metodu.

Co program říká o své práci:

- **Počítá se:** při delším výpočtu zůstanou staré výsledky vidět, šedě a s čárkovaným okrajem, a program napíše, že jsou neaktuální.
- **Nezdařilo se:** zpráva zůstane nad prací, dokud se věc nevyřeší nebo ji nezavřete. Řekne, co se stalo, a nabídne, jak dál. Vaše zadání zůstává.
- **Podařilo se:** řekne to řádek dole, například že je soubor uložený.

## Zadání

- Výpočet má libovolný počet **položek**, například „Kolej 1, širá trať“ a „Výhybka“. Každá položka může mít konstrukční a podkladní vrstvy, kolejnici s pražci a
  kolejovým ložem, bezstykovou kolej a mezní hodnoty.
- **Kola** jsou v tabulce. **Přidat více kol** jich přidá najednou mnoho, se stejnou silou a ve stejných vzdálenostech, například celý vůz. Výpočet
  jich vezme nejvýše 200.
- **Vrstvy** leží jako v koleji, nejnižší je poslední. Nová se přidá dole; šipkami ji posunete. Druh vrstvy a to, co leží pod vrstvami, výpočet nepotřebuje. Dávají
  plochám jména: **pláň tělesa železničního spodku** pod kolejovým ložem, **zemní pláň** pod konstrukční vrstvou a **subpláň** pod podkladní vrstvou. Bez nich se
  výsledky jmenují podle vrstvy.
- **Neutrální teplota** je teplota kolejnice bez síly od teploty. Buď ji zadáte, nebo ji program určí z napínání: spočítá **upínací teplotu**
  z prodloužení a dál ji bere jako neutrální. S **dovolenou upínací teplotou** ji neporovnává, to zkontrolujte sami podle předpisu.
- Desetinnou značkou může být čárka i tečka. Tisíce neoddělujte: číslo jako 1.234, které by mohlo znamenat tisíce, program odmítne.
- Do pole lze napsat i výpočet, například 300+64 nebo 900/2. Až pole opustíte, nahradí ho výsledek na 12 číslic. Znaménka jsou + − * a /, bez závorek.
- Změna jednotky nemění číslo, které jste zadali.
- **Mezní hodnoty** zadáváte vy podle norem a požadavků projektu. Program žádné neobsahuje.
  U výsledku zvolte **Přidat mez**, nebo na mez klepněte a upravte ji. Napište k ní zdroj, objeví se v každém dokumentu.
- Hodnotu mimo rozsah metody program odmítne a uvede rozsah i důvod. Klepnutím na hlášení se dostanete k poli.

## Kontrola výsledku

Každý krok ukazuje

1. vzorec,
2. vzorec s dosazenými čísly v jednotkách, které jste zadali,
3. výsledek zaokrouhlený pro čtení; výpočet používá všechny číslice,
4. význam každé značky a původ její hodnoty: **váš vstup** vede k poli, číslo v závorce k dřívějšímu kroku.

Zelená **fajfka** u kroku znamená: program přečetl vzorec, který vidíte, vypočítal ho podruhé a vyšlo stejné číslo do poslední číslice. Kdyby nevyšlo, krok to
řekne červeně. Fajfka dokládá, že vzorec na obrazovce je ten, který byl použit. Zda se metoda hodí pro vaši kolej, rozhodujete vy; zdroj a rozsah každé metody najdete v části
**Metody**.

Některé hodnoty nemají uzavřený vzorec, například místo největšího momentu. Krok pak říká, jak byla hodnota nalezena.

**Příklady** vypočítají na vašem počítači 28 příkladů a porovnají je se známými výsledky: sedm lze sledovat z hlavy, ostatní jsou publikované a mají uvedený
zdroj. Pokud některý nesouhlasí, program nepoužívejte a nahlaste to.

## Výstupy

| Potřebujete | Zvolte |
|---|---|
| každý krok jako dokument | **Výpočetní list**, skupina Export: LaTeX, Markdown nebo Vytisknout; většina systémů umí tisknout do PDF |
| jeden vzorec | **Kopírovat LaTeX** nebo **Kopírovat pro Word** pod krokem. Druhé vložte do Wordu jen jako text a vznikne vzorec |
| posouzení všech mezí po položkách | **Posouzení**; výsledek tam vede ke svému postupu |
| výsledky pro COYPU Builder | **Posouzení**, skupina Dokumenty pro COYPU Builder |

Soubor LaTeX lze bez úprav přeložit pomocí pdfLaTeX, XeLaTeX nebo LuaLaTeX.

## Soubory

Výpočet se ukládá jako soubor `.coypud`. Obsahuje, co jste zadali, bez výsledků a bez názvů složek. Může být nedokončený. Má trvalé id, podle kterého ho COYPU
Builder znovu najde; **Uložit jako** do jiného souboru vytvoří samostatný výpočet s vlastním id. Použijte to
pro variantu a soubor nekopírujte ve složce: oba soubory by měly stejné id.

Aplikace otevře také vstupní dokument z programu COYPU Builder (`.input.designer.json`). Jeho prvky se stanou položkami a ponechají si id z Builderu. Položky, které
přidáte sami, se do Builderu nevracejí.

Aplikace pracuje bez internetu a nic neodesílá.
