# Práce s aplikací

*[English](manual.md)*

> **Výsledky musí před použitím zkontrolovat kvalifikovaná osoba.** Program tuto kontrolu usnadňuje, ale nenahrazuje.
> [Co je prokázáno a co ne (anglicky)](verification.md)

## První kroky

1. Otevřete **Příklady**. První z nich je „Jedno kolo na kolejnici“; má kulatá čísla, takže každý krok lze sledovat z hlavy. Zvolte **Otevřít jako výpočet**.
2. Změňte vlevo některé číslo. Výsledky vpravo se změní s ním.
3. Klepněte na výsledek. Pod tabulkou uvidíte postup, který k němu vede.

Chcete-li začít prázdným formulářem, zvolte **Nový** a potom, co se má počítat. Formulář řekne, co ještě chybí. Metodu ani hodnotu za vás nikdy nevybere.

V části **Nastavení** je jazyk a barvy: světlé, tmavé, nebo podle nastavení systému.

## Zadání

- Výpočet má libovolný počet **položek**, například „Kolej 1, širá trať“ a „Výhybka“. Každá položka může mít vrstvy spodku, kolejnici s pražci a
  kolejovým ložem, bezstykovou kolej a mezní hodnoty.
- Desetinnou značkou může být čárka i tečka. Tisíce neoddělujte: číslo jako 1.234, které by mohlo znamenat tisíce, program odmítne.
- Změna jednotky nemění číslo, které jste zadali.
- **Mezní hodnoty** zadáváte vy podle norem a požadavků projektu. Program žádné neobsahuje. K mezi napište její zdroj, objeví se v každém dokumentu.
- Hodnotu mimo rozsah metody program odmítne a uvede rozsah i důvod. Klepnutím na hlášení se dostanete k poli.

## Kontrola výsledku

Každý krok ukazuje

1. vzorec,
2. vzorec s dosazenými čísly v jednotkách, které jste zadali,
3. výsledek zaokrouhlený pro čtení; výpočet používá všechny číslice,
4. význam každé značky a původ její hodnoty: **váš vstup** vede k poli, číslo v závorce k dřívějšímu kroku.

Zelená **fajfka** u kroku znamená: program přečetl vzorec, který vidíte, vypočítal ho podruhé a vyšlo stejné číslo do posledního bitu. Kdyby nevyšlo, krok to
řekne červeně. Fajfka dokládá, že vzorec na obrazovce je ten, který byl použit. Zda se metoda hodí pro vaši kolej, rozhodujete vy; zdroj a rozsah každé metody najdete v části
**Metody**.

Některé hodnoty nemají uzavřený vzorec, například místo největšího momentu. Krok pak říká, jak byla hodnota nalezena.

**Příklady** vypočítají na vašem počítači 28 příkladů a porovnají je se známými výsledky: sedm lze sledovat z hlavy, ostatní jsou publikované a mají uvedený
zdroj. Pokud některý nesouhlasí, program nepoužívejte a nahlaste to.

## Výstupy

| Potřebujete | Zvolte |
|---|---|
| každý krok jako dokument | **Výpočetní list**, skupina Export: LaTeX, Markdown nebo Tisk; většina systémů umí tisknout do PDF |
| jeden vzorec | **Kopírovat LaTeX** nebo **Kopírovat pro Word** pod krokem. Druhé vložte do Wordu jen jako text a vznikne vzorec |
| posouzení všech mezí | **Posouzení** |
| výsledky pro COYPU Builder | **Posouzení**, skupina Dokumenty pro COYPU Builder |

Soubor LaTeX lze bez úprav přeložit pomocí pdfLaTeX, XeLaTeX nebo LuaLaTeX.

## Soubory

Výpočet se ukládá jako soubor `.coypud`. Obsahuje, co jste zadali, bez výsledků a bez názvů složek. Může být nedokončený. Má trvalé id, podle kterého ho COYPU
Builder znovu najde; **Uložit jako** do jiného souboru vytvoří samostatný výpočet s vlastním id. Použijte to
pro variantu a soubor nekopírujte ve složce: oba soubory by měly stejné id.

Aplikace otevře také vstupní dokument z programu COYPU Builder (`.input.designer.json`). Jeho prvky se stanou položkami a ponechají si id z Builderu. Položky, které
přidáte sami, se do Builderu nevracejí.

Aplikace pracuje bez internetu a nic neodesílá.
