# Using the app

*[Česky](manual.cs.md)*

> **The results must be checked by a qualified person before they are used.** The program makes that check easier; it does not replace it.
> [What is proven, and what is not](verification.md)

## First steps

1. Open **Examples**. The first one is "One wheel on a rail"; its numbers are round, so every step can be followed in the head. Choose **Open as a calculation**.
2. Change a number on the left. The results on the right change with it.
3. Click a result. Below the table you see the steps to it.

To begin with an empty form, choose **New** and then what to calculate. The form says what is still missing. It never chooses a method or a value for you.

**Settings** has the language and the theme: light, dark, or the same as the system.

## Input

- One calculation has any number of **items**, for example "Track 1, open line" and "Turnout". Each item can have substructure layers, a rail with
  sleepers and ballast, a welded rail, and limits.
- A comma and a point are both a decimal mark. Do not separate thousands: a number such as 1,234, which could be meant as thousands, is refused.
- A new unit does not change the number that you typed.
- **Limits** are yours: take them from the standards and requirements of your project. The program contains none. Write the source beside the limit, and it
  appears in every document.
- A value outside the range of a method is refused, with the range and the reason. Click the message to go to the field.

## Checking a result

Each step shows

1. the formula,
2. the formula with the numbers in it, in the units that you entered,
3. the result, rounded for reading; the calculation uses all digits,
4. what each symbol means, and where its value comes from: **your input** leads to the field, a number in brackets to the earlier step.

The green **tick** beside a step means: the program has read the formula that you see and calculated it a second time, and the same number came out to the last
digit. If it did not, the step says so in red. The tick shows that the formula on the screen is the one that was used. Whether the method fits your track is your decision; **Methods** gives the
source and the range of each.

Some values have no closed formula, such as the place of the greatest moment. The step then says how the value was found.

**Examples** calculates 28 examples on your computer and compares them with known results: seven to follow in the head, the others published, with their
source. If one does not agree, do not use the program and report it.

## Taking it with you

| You want | Choose |
|---|---|
| every step as a document | **Calculation sheet**, group Export: LaTeX, Markdown or Print; most systems can print to PDF |
| one formula | **Copy LaTeX** or **Copy for Word** below the step. Paste the second into Word as text only, and it becomes a formula |
| the verdict on all limits | **Review** |
| the results for COYPU Builder | **Review**, group Documents for COYPU Builder |

The LaTeX file compiles as it is with pdfLaTeX, XeLaTeX or LuaLaTeX.

## Files

A calculation is saved as a `.coypud` file. It holds what you entered, no results and no folder names. It can be unfinished. It has a permanent id, by which COYPU
Builder can find it again; **Save as** into another file makes a separate calculation with an id of its own. Do this for a
variant, and do not copy the file in its folder: both files would then have one id.

The app also opens an input document from COYPU Builder (`.input.designer.json`). Its elements become items and keep Builder's ids. Items that you
add yourself do not go back to Builder.

The app works without the internet and sends nothing.
