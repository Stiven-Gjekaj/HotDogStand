<div align="center">
  <a href="README.md"><img src="assets/hotdogstand.svg" alt="HotDogStand" height="44"></a>
</div>

# Changelog

Every release is written here, newest first. A version is `MAJOR.MINOR.PATCH`.
From 1.0.0, a release in the same major version opens each workspace file and
reads each JSON export that an earlier release of that major version wrote. A
change that breaks this raises the major number. A change that adds to the
schema or to the export raises the minor number. Before 1.0.0, such a change
raised the minor number. A new release always opens a workspace file from an
older one.

## Unreleased

### Corrections

- The first click on a button, a check box, or a combo box works. Before, it
  only took the focus, and the person clicked again.
- The scroll thumb follows the mouse wheel after a click on the scroll bar.
- The scroll thumb stays under the pointer during a drag.
- The rows of a list, the text of a field with many lines, the preview, and
  the history end at the scroll bar. Before, they went below it.

## 1.0.0 (2026-11-13)

The first stable release. It has the features of 0.2.0 and no new ones.

### Stable formats

- The workspace file and the JSON export, version 1, are stable. Each later
  1.x release opens the workspace files and reads the exports of 1.0.0 and of
  each 0.x release.

### Known problems

- The packages are not signed. Windows SmartScreen and macOS Gatekeeper warn
  before the first start. The readme says how to open the application.

## 0.2.0 (2026-10-16)

This release opens more than one workspace, imports an export, and makes a
backup of the open workspace.

### Workspaces

- Make, open, and switch workspaces with File > New Workspace, File > Open
  Workspace, and File > Open Recent. On Windows and Linux, the Workspace
  button of the command bar gives the same items.
- The application opens the workspace that you opened last.
- When a workspace has no name, the title of the main window shows the name
  of its file.
- A warning asks before a change of workspace closes the open ticket windows.
- HotDogStand marks each workspace file. It refuses a database of another
  program and does not change it. A file from 0.1 opens and gets the mark.
- The theme, dark mode, the frame, and the recent workspaces are in a
  settings file in the data directory. They are the same for each workspace.

### Your data

- File > Import from JSON puts a JSON export in a new workspace file. Each
  record keeps its number. It refuses an export from a newer version.
- File > Back Up Now copies the open workspace to a file, with the backup API
  of SQLite.

### Tests

- The smoke test exports the workspace, makes a backup, and imports the
  export.

### Known problems

- The packages are not signed. Windows SmartScreen and macOS Gatekeeper warn
  before the first start. The readme says how to open the application.

## 0.1.1 (2026-10-06)

This release corrects the problems that 0.1.0 had.

### Corrections

- On macOS, the menus of the menu bar stay while any window of HotDogStand
  has the focus. In 0.1.0 they showed only with the main window.
- Markdown in italics shows in italics. The font is now Open Sans, which has
  an italic face for each weight. Open Sans replaces Selawik.
- A click on a link in Markdown opens it, when it is a web page or an e-mail
  address. A link of another kind stays closed.
- On Linux, the application starts when the backend does not take the desktop
  id.

### Tests

- A smoke test starts the application on Linux, macOS, and Windows in CI. It
  makes a ticket, opens it, adds a comment, and closes it, through the
  accessible controls of the windows.

### Known problems

- The packages are not signed. Windows SmartScreen and macOS Gatekeeper warn
  before the first start. The readme says how to open the application.
- A click on a link was tested by its rule, not by a click in the running
  application.

## 0.1.0 (2026-10-04)

The first release. HotDogStand keeps the tickets of one workspace in one
SQLite file on your computer, and shows them in windows with the look of
Windows 7.

### Tickets

- Create, edit, assign, comment on, close, and reopen a ticket.
- A title, a description, a status, a priority, an assignee, and labels.
- The description and the comments use Markdown.
- Edit a comment after you add it.
- A history that records each change, with its time.
- People to assign tickets to, and labels with a color. A person who leaves
  is hidden, not deleted.

### The windows

- A list that sorts by each column and filters by status, priority,
  assignee, label, and words in the title.
- A window for each ticket, with the tabs General and History. More than one
  can be open.
- A glass frame drawn by the application, or the frame of the system.
- Two themes, Aero and Hot Dog Stand, each with a dark form.
- The Selawik font, in the binary.
- Access keys, keyboard shortcuts, and accessible roles for screen readers.
- On macOS, the menus are in the menu bar of the system.

### Your data

- Export the full workspace to JSON, or the list as you see it to CSV.
- The workspace file opens in each later version.

### Packages

- Windows: a zip file with `HotDogStand.exe`, which has its icon.
- macOS: `HotDogStand.app`, for Apple silicon and for Intel.
- Linux: an archive with the program, its icons, its desktop entry, and an
  install script. Built on Ubuntu 22.04.

### Known problems

- The packages are not signed. Windows SmartScreen and macOS Gatekeeper warn
  before the first start. The readme says how to open the application.
- On macOS, the menus of the menu bar show only while the main window has the
  focus.
- Selawik has no italic face, so Markdown in italics shows upright.
- A click on a link in Markdown does nothing.
