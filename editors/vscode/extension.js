// The Lohk extension for VS Code (D193): Lohk's language server (D7, D199), the Run and Debug buttons (D200, D202),
// the marks on lines where a script can pause (D52), and two suggestions made once each, Auto Save (D197) and Unio's
// colours (D78). Everything the editor says about a script comes from the language server, which checks it as
// `lohk run` does (D196).
'use strict';

const path = require('path');
const fs = require('fs');
const vscode = require('vscode');
const { LanguageClient } = require('vscode-languageclient/node');

let client;
// The doors status of each script, from the language server (D192, D200).
const statuses = new Map();
// The lines where each script can pause, counting from 0 (D52).
const pauses = new Map();
// The arguments each script lends a `mut` parameter, which the call can change (D225).
const changes = new Map();
// The line the cursor was last said to be on, for each script (D196, D206).
const cursors = new Map();

/** A program that comes with the extension, or the one a setting names. */
function program(context, setting, name) {
  const chosen = vscode.workspace.getConfiguration('lohk').get(setting);
  if (chosen) {
    return chosen;
  }
  // Windows names its programs with `.exe`.
  const file = process.platform === 'win32' ? `${name}.exe` : name;
  const bundled = context.asAbsolutePath(path.join('bin', file));
  if (!fs.existsSync(bundled)) {
    return file;
  }
  // A .vsix is a zip, which can lose a program's permission to run on macOS and Linux.
  if (process.platform !== 'win32') {
    try {
      fs.chmodSync(bundled, 0o755);
    } catch (_) {
      // Left as it is: running it says why, if it can't.
    }
  }
  return bundled;
}

function isLohk(document) {
  return document && document.languageId === 'lohk';
}

function sendSettings() {
  if (!client) {
    return;
  }
  const settings = vscode.workspace.getConfiguration('lohk');
  // trace: D208. The notes' settings, off by default. D216: Unio's colours under Solarized, on by default, given
  // by the language server marking Lohk's code `unio`, which the extension's defaults for those two themes colour.
  client.sendNotification('workspace/didChangeConfiguration', {
    settings: {
      lohk: {
        typeNotes: settings.get('typeNotes'),
        blockNotes: settings.get('blockNotes'),
        unioColours: settings.get('unioColoursUnderSolarized'),
      },
    },
  });
}

/** Tells the language server which line the cursor is on, when it changes (D196, D206, D207). */
function sendCursor(editor) {
  if (!client || !editor || !isLohk(editor.document)) {
    return;
  }
  const uri = editor.document.uri.toString();
  const line = editor.selection.active.line;
  if (cursors.get(uri) === line) {
    return;
  }
  cursors.set(uri, line);
  client.sendNotification('lohk/cursor', { uri, line });
}

function showPauses(decoration, editor) {
  if (!editor || !isLohk(editor.document)) {
    return;
  }
  const lines = pauses.get(editor.document.uri.toString()) || [];
  editor.setDecorations(
    decoration,
    lines.map((line) => ({
      range: new vscode.Range(line, 0, line, 0),
      hoverMessage: 'The script can pause on this line, and other tasks can change shared names meanwhile (D52).',
    })),
  );
}

function showChanges(decoration, editor) {
  if (!editor || !isLohk(editor.document)) {
    return;
  }
  const spots = changes.get(editor.document.uri.toString()) || [];
  editor.setDecorations(
    decoration,
    spots.map(({ line, start, end }) => ({
      range: new vscode.Range(line, start, line, end),
      hoverMessage: 'The call can change this: it goes to a `mut` parameter, and takes back what the procedure leaves in it (D225).',
    })),
  );
}

function showStatus(item, editor) {
  const text = editor && isLohk(editor.document) ? statuses.get(editor.document.uri.toString()) : undefined;
  if (!text) {
    item.hide();
    return;
  }
  item.text = '$(plug) Lohk';
  item.tooltip = text;
  item.show();
}

/** The doors a script uses: a game's description, or none (D192, D200). */
async function describedBy(document) {
  if (!client) {
    return null;
  }
  const info = await client.sendRequest('lohk/scriptInfo', { uri: document.uri.toString() });
  return info && info.description ? info.description : null;
}

/** Saves a script, and says so plainly when it uses a game's doors and so runs only in its game (D200). */
async function readyToRun(document) {
  if (document.isUntitled) {
    vscode.window.showInformationMessage('Save the script first, so `lohk run` can read it.');
    return false;
  }
  await document.save();
  const description = await describedBy(document);
  if (description) {
    vscode.window.showInformationMessage(
      `${path.basename(document.fileName)} uses doors from ${path.basename(description)}, so run it from its game.`,
    );
    return false;
  }
  return true;
}

/** trace: D200. The ▶ button: saves the script and runs it with `lohk run` in a terminal. */
async function run(context) {
  const editor = vscode.window.activeTextEditor;
  if (!editor || !isLohk(editor.document) || !(await readyToRun(editor.document))) {
    return;
  }
  const file = editor.document.fileName;
  const lohk = program(context, 'command.path', 'lohk');
  let terminal = vscode.window.terminals.find((open) => open.name === 'Lohk');
  if (!terminal) {
    terminal = vscode.window.createTerminal({ name: 'Lohk' });
  }
  terminal.show(true);
  const quote = (text) => `'${text.replace(/'/g, `'\\''`)}'`;
  terminal.sendText(`cd ${quote(path.dirname(file))} && ${quote(lohk)} run ${quote(path.basename(file))}`);
}

/** trace: D202. The Debug button beside Run: the same script, run under Lohk's debugger. */
async function debug() {
  const editor = vscode.window.activeTextEditor;
  if (!editor || !isLohk(editor.document) || !(await readyToRun(editor.document))) {
    return;
  }
  await vscode.debug.startDebugging(vscode.workspace.getWorkspaceFolder(editor.document.uri), {
    type: 'lohk',
    request: 'launch',
    name: `Debug ${path.basename(editor.document.fileName)}`,
    program: editor.document.fileName,
  });
}

/** trace: D78, D197. Each suggestion is made once, when the extension is first installed. */
async function suggestOnce(context) {
  const files = vscode.workspace.getConfiguration('files');
  if (!context.globalState.get('lohk.autoSaveSuggested')) {
    await context.globalState.update('lohk.autoSaveSuggested', true);
    if (files.get('autoSave') === 'off') {
      const choice = await vscode.window.showInformationMessage(
        "Lohk checks a script as it's on screen, saved or not, but running it reads its file. Turn on Auto Save, so the two always agree?",
        'Turn on Auto Save',
        'No',
      );
      if (choice === 'Turn on Auto Save') {
        await files.update('autoSave', 'afterDelay', vscode.ConfigurationTarget.Global);
      }
    }
  }
  if (!context.globalState.get('lohk.themeSuggested')) {
    await context.globalState.update('lohk.themeSuggested', true);
    const choice = await vscode.window.showInformationMessage(
      "Lohk comes with Unio's colours as a theme. Try them?",
      'Unio Dark',
      'Unio Light',
      'No',
    );
    if (choice === 'Unio Dark' || choice === 'Unio Light') {
      await vscode.workspace.getConfiguration('workbench').update('colorTheme', choice, vscode.ConfigurationTarget.Global);
    }
  }
}

/** trace: D202. The debugger: `lohk debug` for a script that needs no game, or a game's own port to attach to. */
class DebugAdapterFactory {
  constructor(context) {
    this.context = context;
  }

  createDebugAdapterDescriptor(session) {
    const configuration = session.configuration;
    if (configuration.request === 'attach') {
      return new vscode.DebugAdapterServer(configuration.port, configuration.host || '127.0.0.1');
    }
    return new vscode.DebugAdapterExecutable(program(this.context, 'command.path', 'lohk'), ['debug']);
  }
}

async function activate(context) {
  const serverPath = program(context, 'languageServer.path', 'lohk-language-server');
  client = new LanguageClient(
    'lohk',
    'Lohk',
    { command: serverPath, args: [] },
    {
      documentSelector: [
        { scheme: 'file', language: 'lohk' },
        { scheme: 'untitled', language: 'lohk' },
      ],
    },
  );
  const decoration = vscode.window.createTextEditorDecorationType({
    gutterIconPath: context.asAbsolutePath(path.join('images', 'pause.svg')),
    gutterIconSize: 'contain',
  });
  const statusItem = vscode.window.createStatusBarItem(vscode.StatusBarAlignment.Right, 100);
  // trace: D225. An argument a call can change is underlined, dotted, in the text's own colour; it's never a mark in
  // the problems list, which holds only refusals (D206).
  const changing = vscode.window.createTextEditorDecorationType({
    textDecoration: 'underline dotted',
  });
  context.subscriptions.push(decoration, statusItem, changing);
  client.onNotification('lohk/changes', ({ uri, spots }) => {
    changes.set(uri, spots);
    vscode.window.visibleTextEditors
      .filter((editor) => editor.document.uri.toString() === uri)
      .forEach((editor) => showChanges(changing, editor));
  });
  client.onNotification('lohk/pauses', ({ uri, lines }) => {
    pauses.set(uri, lines);
    vscode.window.visibleTextEditors
      .filter((editor) => editor.document.uri.toString() === uri)
      .forEach((editor) => showPauses(decoration, editor));
  });
  client.onNotification('lohk/status', ({ uri, text }) => {
    statuses.set(uri, text);
    showStatus(statusItem, vscode.window.activeTextEditor);
  });
  await client.start();
  sendSettings();
  context.subscriptions.push(
    vscode.workspace.onDidChangeConfiguration((event) => {
      if (event.affectsConfiguration('lohk')) {
        sendSettings();
      }
    }),
    vscode.window.onDidChangeTextEditorSelection((event) => sendCursor(event.textEditor)),
    vscode.window.onDidChangeActiveTextEditor((editor) => {
      sendCursor(editor);
      showPauses(decoration, editor);
      showChanges(changing, editor);
      showStatus(statusItem, editor);
    }),
    vscode.commands.registerCommand('lohk.run', () => run(context)),
    vscode.commands.registerCommand('lohk.debug', () => debug()),
    vscode.debug.registerDebugAdapterDescriptorFactory('lohk', new DebugAdapterFactory(context)),
  );
  sendCursor(vscode.window.activeTextEditor);
  suggestOnce(context);
}

function deactivate() {
  return client ? client.stop() : undefined;
}

module.exports = { activate, deactivate };
