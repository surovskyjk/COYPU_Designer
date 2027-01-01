# Copies from the COYPU design manual

The colours, sizes, font, icons, signs and logo that all COYPU programs share. They come unchanged from
[COYPU_UI](https://github.com/surovskyjk/COYPU_UI); `source.json` names the version, the commit and the SHA-256 of every file, and a test compares them.

**Do not edit a file here.** What is wrong or missing belongs into the manual, so that every program gets it.

To take a new version or another file: add the file to the list in `source.json`, then run in `app/`

```text
npm run look -- <folder with a clone of COYPU_UI>
```

It copies the files and makes the icons of the program in `app/src-tauri/icons` from the logo.
The font is under the SIL Open Font License in `fonts/OFL.txt`, everything else under the MIT licence.
