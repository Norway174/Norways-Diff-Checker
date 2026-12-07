<p align="center">
	<img src="assets/app-icon.png" alt="Norways Diff Checker app icon" width="128">
</p>

# Norways Diff Checker

A free, open sourced and fully offline & local Diff Checker. Supporting Images, Text, Documents and Folder comparisons.

## App preview

<table>
	<tr>
		<td width="50%">
			<img src="assets/app-preview/comparison-type-chooser.png" alt="Chooser for text, image, document, spreadsheet, and folder comparisons">
			<br><strong>Comparison chooser</strong> - Start a new comparison or reopen a recent pair.
		</td>
		<td width="50%">
			<img src="assets/app-preview/text-comparison-results.png" alt="Side-by-side text comparison with highlighted changes">
			<br><strong>Text comparison</strong> - Review changes side by side and accept either version.
		</td>
	</tr>
	<tr>
		<td width="50%">
			<img src="assets/app-preview/image-comparison-split-view.png" alt="Split image comparison with pixel comparison controls">
			<br><strong>Image comparison</strong> - Inspect images in a split view with threshold controls.
		</td>
		<td width="50%">
			<img src="assets/app-preview/text-comparison-empty.png" alt="Empty text comparison workspace ready for two inputs">
			<br><strong>Text workspace</strong> - Paste text or browse for files on either side.
		</td>
	</tr>
</table>

## Comparison workspace

- **Text:** pasted or file-backed text and code, side-by-side or unified diff, word and character precision, syntax highlighting, edits, change navigation and acceptance, ignore rules, and PDF/merged-text export.
- **Images:** JPG, PNG, WebP, GIF, HEIC, and PDF pages, multiple overlay views, pixel threshold and region grouping, manual and automatic alignment, perspective adjustment, OCR, EXIF details, scan presets, and PNG export.
- **Documents:** DOCX, PDF, and PPTX pairs, extracted and rendered views, scanned-page and embedded-image OCR, text and structure changes, PDF page ordering, password-protected PDFs, redline decisions, and PDF/DOCX exports.
- **Excel:** XLSX, XLS, CSV, TSV, and ODS pairs, sheet and formula modes, inserted row and column alignment, sorting, date normalization, redline and multi-pane views, PDF and XLSX exports.
- **Folders:** recursive path, metadata, and content-hash comparison, glob exclusions, filters, search, and opening matched file pairs in tabs.

The app opens a Welcome tab by default; Settings can restore the previous tabs instead. Click **+** to open another Welcome tab. Browse or drop files into **Original** and **Changed**, or click two entries in **Recent files** to fill the slots in order. Once both inputs are present, the app chooses a compatible comparison type and starts comparing in the same tab. You can also select a type up front from the Welcome page or its title menu. Recent files show image thumbnails and file-type icons. Click the **×** next to an entry to remove it from history without deleting the file or clearing a selected input. Drop three or more inputs to open a pairing chooser. Project files contain snapshots and options; folder projects keep their root paths and scan manifest.

Click the **comparison title** in the header to switch between modes or rename the tab. The selected files stay in place when you switch modes, even if the new mode can't read them. Errors appear in the comparison area instead of replacing the filenames. **Recent files** shows the same list in every comparison dropdown and on Welcome, regardless of file type, with thumbnails for images. If a recent file isn’t compatible with the current comparison, switch comparison types from the title menu or choose another file. In Images, an unsupported selection is shown as an error on its side of the comparison. Use the **×** on a file entry to remove it from history without changing either comparison input. Use the **×** in the Original or Changed box to clear only that input without removing it from history.

Settings can add **Compare this file** and **Compare this folder** to Windows Explorer. If the app is already running, a single compatible input goes into the selected comparison in the last-used window. It fills an empty side first, or replaces **Changed** when both sides are filled. If no compatible comparison is selected, it opens a new tab in that window. A cold launch opens a new comparison.

Image previews appear as soon as you select an image, even on Welcome. In an Images tab, previews and input errors appear directly in the comparison area. A single selected image can be previewed on its own. With two selected images, the comparison shows one aligned preview using the final image layers, without separate loading previews for each side. Split, slider, fade, and flicker use the same controls and canvas during and after pixel analysis. Computed outputs such as highlights and OCR appear when analysis finishes.

Text files also preview before a second input is selected. File previews are read-only until you click **Edit**. **Cancel** discards the draft; **Save** overwrites the selected UTF-8 file and refreshes the comparison. If the file changed on disk after the preview was loaded, the app refuses to overwrite it. Pasted text remains editable without writing a file.

Comparisons run in the background. When all comparison workers are busy, additional comparisons show **Queued**; you can switch tabs or cancel while they wait. Large text replacements show the full diff without inline character highlights to keep the results easier to render.

## Download

Download the latest installer or portable app from the [GitHub Releases page](https://github.com/Norway174/Norways-Diff-Checker/releases).

Installed copies check the release GitHub marks as **Latest**. The updater compares the release title with the installed version as exact strings, without interpreting them as numbers. If the strings differ, it offers that release—even if its version looks older. Portable and development copies do not self-update. **Update Now** closes the app, installs silently, and reopens the app after a successful update. If installation fails, Windows displays an error and the updater records details in `cache\updates\last-error.txt` under the app’s data folder.

## Issues

Found a bug or have a feature request? Please post it on the [GitHub Issues page](https://github.com/Norway174/Norways-Diff-Checker/issues).

## Optional dependencies

PDFium, OCR models, and LibreOffice are separate optional downloads in Settings. PDFium is needed for PDF rendering and text extraction; OCR models are needed for image and scanned-page text recognition; LibreOffice is needed for rendered Word and presentation pages. Downloaded dependencies stay in the app data folder and work offline afterward.

The optional PDFium library comes from [pdfium-binaries](https://github.com/bblanchon/pdfium-binaries) and retains its license in `src-tauri/binaries/PDFIUM-LICENSE`. The optional OCR models come from [ocrs](https://github.com/robertknight/ocrs) under CC BY-SA 4.0; see `src-tauri/models/LICENSE.md`.

The app can automatically download & install these dependencies with one click. Options for this can be found in the app settings.

## Developers

The desktop shell and comparison engine use Rust and Tauri 2, with a React interface. On Windows, install the Rust MSVC toolchain, Microsoft C++ Build Tools, WebView2, and Node.js with npm.

Install dependencies and start the development app:

```powershell
npm ci
npm run start
```

Build the portable executable locally:

```powershell
npm run build:app
```

The executable is written to `src-tauri/target/release`.

### App data

The default install and data folder is `%LOCALAPPDATA%\NorwaysDiffChecker`, with the self-contained application executable and `preferences.json` directly in that folder. The installer can use any location and records that root in `HKCU\Software\NorwaysDiffChecker\AppPath`. On startup, the app looks for settings beside its executable and one folder above it, then uses the registered install root, then checks the default Local AppData root. If none exists, it creates settings beside the executable, which lets a portable copy run from any folder.
