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

The app opens a Welcome tab by default. Settings can restore previous tabs instead. Click **+** to start another comparison.

- Press **Ctrl+V** or **Shift+Insert** to paste copied files, folders, screenshots, text or paths. Windows **Copy as path** quotes and one path per line are supported. Hover over **Original** or **Changed** to paste directly into that side. Away from the boxes, paste works normally in editable text fields. Use the paste button on either side to choose a comparison input directly.
- Drop onto **Original** or **Changed**, use **Browse…** for files or the folder icon on Welcome for directories, or choose recent files. In Folders mode **Browse…** selects directories.
- Without an explicit side, the first input fills Original, then Changed. In a full compatible comparison a single untargeted input replaces Changed. Two inputs start a comparison together. Three or more open a chooser where the selected pair determines the available modes.
- Welcome detects the comparison type when both sides are ready. A compatible mode selected up front takes priority. A new pair opens separately when a comparison is already populated.
- Click an image thumbnail in **Original** or **Changed** to open a larger preview. Press **Esc** to close it. Other inputs show a file-type icon.
- Pasted screenshots and their comparison previews are removed when the app exits normally. The next launch clears screenshots and previews left by an interrupted session. Pasted text and screenshots stay out of recent files and restored tabs.

Click the **comparison title** in the header to switch between modes or rename the tab. The selected files stay in place when you switch modes, even if the new mode can't read them. Errors appear in the comparison area instead of replacing the filenames. **Recent files** shows the same list in every comparison dropdown and on Welcome, regardless of file type, with thumbnails for images. A single input requiring a different mode can open in a new tab. A file with an unknown extension selected for a specific side is checked against the current mode. Hover over a recent file or an input box to reveal **×**, or focus the item and press **Delete**. Removing a recent file only changes history. Clearing Original or Changed only clears that side. Neither action deletes the file from disk.

Settings can add **Compare this file** and **Compare this folder** to Windows Explorer. If the app is already running, a single compatible input goes into the selected comparison in the last-used window. It fills an empty side first, or replaces **Changed** when both sides are filled. If no compatible comparison is selected, it opens a new tab in that window. A cold launch opens a new comparison.

Image previews appear as soon as you select an image, even on Welcome. In an Images tab, previews and input errors appear directly in the comparison area. A single selected image can be previewed on its own. With two selected images, the comparison shows one aligned preview using the final image layers, without separate loading previews for each side. Split, slider, fade, and flicker use the same controls and canvas during and after pixel analysis. Computed outputs such as highlights and OCR appear when analysis finishes.

Text files also preview before a second input is selected. File previews are read-only until you click **Edit**. **Cancel** discards the draft; **Save** overwrites the selected UTF-8 file and refreshes the comparison. If the file changed on disk after the preview was loaded, the app refuses to overwrite it. Pasted text remains editable without writing a file.

Comparisons run in the background. When all comparison workers are busy, additional comparisons show **Queued**; you can switch tabs or cancel while they wait. Large text replacements show the full diff without inline character highlights to keep the results easier to render.

## Download

Download the latest installer or portable app from the [GitHub Releases page](https://github.com/Norway174/Norways-Diff-Checker/releases).

Installed copies check the release GitHub marks as **Latest**. The updater compares the release title with the installed version as exact strings, without interpreting them as numbers. If the strings differ, it offers that release—even if its version looks older. Portable and development copies do not self-update. **Update Now** closes the app, installs silently, and reopens the app after a successful update. **Update on Close** installs after the last window closes and leaves the app closed. If installation fails, Windows displays an error and the updater records details in `cache\updates\last-error.txt` under the app’s data folder.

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

The default install folder is %LOCALAPPDATA%\NorwaysDiffChecker. The installer registers the chosen folder in HKCU\Software\NorwaysDiffChecker\AppPath and updates an installed copy in place. Uninstall removes the program and its shortcuts while preserving local preferences, downloaded dependencies, and user files.

Both installed and portable copies store preferences.json and downloaded dependencies beside the executable. Each portable copy uses its own folder and can run from any writable location.
