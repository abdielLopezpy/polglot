import * as fs from "fs";
import * as path from "path";
import * as os from "os";
import * as cp from "child_process";
import {
  workspace,
  ExtensionContext,
  window,
  StatusBarItem,
  StatusBarAlignment,
  commands,
} from "vscode";
import {
  LanguageClient,
  LanguageClientOptions,
  ServerOptions,
  TransportKind,
} from "vscode-languageclient/node";

let client: LanguageClient;
let statusBarItem: StatusBarItem;
let playButton: StatusBarItem;
let ttsProcess: cp.ChildProcess | undefined;
let isReading = false;
let detectedLanguage = "Unknown";
const outputChannel = window.createOutputChannel("Polglot");

function findServerBinary(extensionPath: string): string | undefined {
  const ext = os.platform() === "win32" ? ".exe" : "";
  const binaryName = `polglot-lsp${ext}`;

  const config = workspace.getConfiguration("polglot");
  const configPath = config.get<string>("serverPath", "");
  if (configPath && fs.existsSync(configPath)) {
    outputChannel.appendLine(`Found binary via config: ${configPath}`);
    return configPath;
  }

  const workspaceFolders = workspace.workspaceFolders;
  if (workspaceFolders) {
    for (const folder of workspaceFolders) {
      const wsPath = path.join(folder.uri.fsPath, "target", "release", binaryName);
      if (fs.existsSync(wsPath)) {
        outputChannel.appendLine(`Found binary in workspace: ${wsPath}`);
        return wsPath;
      }
    }
  }

  const devPath = path.join(extensionPath, "..", "..", "target", "release", binaryName);
  if (fs.existsSync(devPath)) {
    outputChannel.appendLine(`Found binary relative to extension: ${devPath}`);
    return devPath;
  }

  try {
    const cmd = os.platform() === "win32" ? "where" : "which";
    const result = cp.execSync(`${cmd} polglot-lsp`, { encoding: "utf-8" }).trim();
    if (result && fs.existsSync(result.split("\n")[0])) {
      const found = result.split("\n")[0].trim();
      outputChannel.appendLine(`Found binary in PATH: ${found}`);
      return found;
    }
  } catch {
    // not in PATH
  }

  return undefined;
}

/** Strip markdown syntax to get plain text for TTS */
function stripMarkdown(text: string): string {
  return text
    .replace(/^#{1,6}\s+/gm, "")          // headings
    .replace(/```[\s\S]*?```/g, "")         // code blocks
    .replace(/`[^`]+`/g, "")               // inline code
    .replace(/!\[.*?\]\(.*?\)/g, "")        // images
    .replace(/\[([^\]]+)\]\(.*?\)/g, "$1")  // links -> text only
    .replace(/(\*\*|__)(.*?)\1/g, "$2")     // bold
    .replace(/(\*|_)(.*?)\1/g, "$2")        // italic
    .replace(/~~(.*?)~~/g, "$1")            // strikethrough
    .replace(/^\s*[-*+]\s+/gm, "")         // unordered list markers
    .replace(/^\s*\d+\.\s+/gm, "")         // ordered list markers
    .replace(/^>\s+/gm, "")                // blockquotes
    .replace(/^---+$/gm, "")               // horizontal rules
    .replace(/\|.*\|/g, "")                // table rows
    .replace(/\n{3,}/g, "\n\n")            // collapse blank lines
    .trim();
}

function startReading() {
  const editor = window.activeTextEditor;
  if (!editor || editor.document.languageId !== "markdown") {
    window.showWarningMessage("Polglot: Open a Markdown file first.");
    return;
  }

  if (isReading) {
    stopReading();
  }

  const text = stripMarkdown(editor.document.getText());
  if (!text.trim()) {
    window.showWarningMessage("Polglot: The document is empty.");
    return;
  }

  outputChannel.appendLine(`Reading aloud (${detectedLanguage}): ${text.substring(0, 100)}...`);

  if (os.platform() === "win32") {
    // Windows: use PowerShell SpeechSynthesizer
    const voice = detectedLanguage === "Español" ? "es-ES" : "en-US";
    const escaped = text.replace(/'/g, "''").replace(/"/g, '`"');
    const script = `
      Add-Type -AssemblyName System.Speech;
      $synth = New-Object System.Speech.Synthesis.SpeechSynthesizer;
      try {
        $synth.SelectVoiceByHints([System.Speech.Synthesis.VoiceGender]::NotSet, [System.Speech.Synthesis.VoiceAge]::NotSet, 0, (New-Object System.Globalization.CultureInfo("${voice}")));
      } catch { }
      $synth.Rate = 1;
      $synth.Speak("${escaped}");
    `;
    ttsProcess = cp.spawn("powershell", ["-NoProfile", "-Command", script], {
      stdio: "ignore",
      windowsHide: true,
    });
  } else if (os.platform() === "darwin") {
    // macOS: use say command
    const voice = detectedLanguage === "Español" ? "Monica" : "Samantha";
    ttsProcess = cp.spawn("say", ["-v", voice, text], { stdio: "ignore" });
  } else {
    // Linux: use espeak
    const voice = detectedLanguage === "Español" ? "es" : "en";
    ttsProcess = cp.spawn("espeak", ["-v", voice, text], { stdio: "ignore" });
  }

  isReading = true;
  playButton.text = "$(debug-stop) Stop";
  playButton.command = "polglot.stopReading";
  playButton.tooltip = "Stop reading";

  ttsProcess?.on("close", () => {
    isReading = false;
    playButton.text = "$(play) Read";
    playButton.command = "polglot.readAloud";
    playButton.tooltip = "Read document aloud";
    ttsProcess = undefined;
  });

  ttsProcess?.on("error", (err) => {
    outputChannel.appendLine(`TTS error: ${err.message}`);
    isReading = false;
    playButton.text = "$(play) Read";
    playButton.command = "polglot.readAloud";
  });
}

function stopReading() {
  if (ttsProcess) {
    ttsProcess.kill();
    ttsProcess = undefined;
  }
  isReading = false;
  playButton.text = "$(play) Read";
  playButton.command = "polglot.readAloud";
  playButton.tooltip = "Read document aloud";
}

export function activate(context: ExtensionContext) {
  const config = workspace.getConfiguration("polglot");

  outputChannel.appendLine(`Extension path: ${context.extensionPath}`);
  outputChannel.appendLine(`Workspace folders: ${workspace.workspaceFolders?.map(f => f.uri.fsPath).join(", ") ?? "none"}`);

  // Register commands
  context.subscriptions.push(
    commands.registerCommand("polglot.readAloud", startReading),
    commands.registerCommand("polglot.stopReading", stopReading)
  );

  // Play button in status bar
  playButton = window.createStatusBarItem(StatusBarAlignment.Right, 101);
  playButton.text = "$(play) Read";
  playButton.command = "polglot.readAloud";
  playButton.tooltip = "Read document aloud";
  playButton.show();
  context.subscriptions.push(playButton);

  // Stats in status bar
  statusBarItem = window.createStatusBarItem(StatusBarAlignment.Right, 100);
  statusBarItem.text = "$(book) Polglot";
  statusBarItem.tooltip = "Polglot — starting...";
  statusBarItem.show();
  context.subscriptions.push(statusBarItem);

  // Find and start LSP server
  const serverPath = findServerBinary(context.extensionPath);

  if (!serverPath) {
    const msg = "Polglot: LSP binary not found. Set \"polglot.serverPath\" in settings or run: cargo build --release -p polglot-lsp";
    window.showErrorMessage(msg);
    outputChannel.appendLine(msg);
    return;
  }

  outputChannel.appendLine(`Using server: ${serverPath}`);

  const serverOptions: ServerOptions = {
    command: serverPath,
    args: [],
    transport: TransportKind.stdio,
  };

  const clientOptions: LanguageClientOptions = {
    documentSelector: [{ scheme: "file", language: "markdown" }],
    outputChannel,
  };

  client = new LanguageClient("polglot", "Polglot", serverOptions, clientOptions);

  client.start().then(
    () => {
      outputChannel.appendLine("LSP client started successfully");
      statusBarItem.tooltip = "Polglot — ready";

      client.onNotification(
        "polglot/documentStats",
        (params: {
          uri: string;
          wordCount: number;
          sectionCount: number;
          readingTimeMinutes: number;
          language: string;
        }) => {
          outputChannel.appendLine(`Stats: ${JSON.stringify(params)}`);
          detectedLanguage = params.language;

          const showReadingTime = config.get<boolean>("showReadingTime", true);
          const parts: string[] = [
            `$(book) ${params.wordCount} words`,
            `${params.sectionCount} sections`,
          ];

          if (showReadingTime) {
            parts.push(`~${params.readingTimeMinutes.toFixed(1)} min`);
          }

          parts.push(params.language);

          statusBarItem.text = parts.join(" | ");
          statusBarItem.tooltip = "Polglot Statistics";
        }
      );
    },
    (err: Error) => {
      const msg = `Polglot: Failed to start LSP — ${err.message}`;
      outputChannel.appendLine(msg);
      window.showErrorMessage(msg);
      statusBarItem.text = "$(error) Polglot";
      statusBarItem.tooltip = msg;
    }
  );

  context.subscriptions.push(client);
}

export function deactivate(): Thenable<void> | undefined {
  stopReading();
  if (!client) {
    return undefined;
  }
  return client.stop();
}
