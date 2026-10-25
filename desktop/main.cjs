const { app, BrowserWindow, Menu, shell, dialog, ipcMain } = require("electron");
const path = require("path");
const fs = require("fs");
const { spawn } = require("child_process");

const APP_NAME = "Mini Gestor";
const CONFIG_PATH = path.join(app.getPath("userData"), "config.json");
const BUNDLED_CONFIG = path.join(__dirname, "config.json");

function readConfig() {
  try {
    if (fs.existsSync(CONFIG_PATH)) {
      return JSON.parse(fs.readFileSync(CONFIG_PATH, "utf8"));
    }
  } catch {
    /* fall through */
  }
  try {
    return JSON.parse(fs.readFileSync(BUNDLED_CONFIG, "utf8"));
  } catch {
    return { url: "http://127.0.0.1:8080", width: 1200, height: 800 };
  }
}

function writeConfig(next) {
  fs.mkdirSync(path.dirname(CONFIG_PATH), { recursive: true });
  fs.writeFileSync(CONFIG_PATH, JSON.stringify(next, null, 2));
}

let mainWindow = null;

function createWindow() {
  const config = readConfig();
  mainWindow = new BrowserWindow({
    width: Number(config.width) || 1200,
    height: Number(config.height) || 800,
    minWidth: 900,
    minHeight: 640,
    title: APP_NAME,
    icon: path.join(__dirname, "icon.ico"),
    backgroundColor: "#141611",
    autoHideMenuBar: false,
    webPreferences: {
      preload: path.join(__dirname, "preload.cjs"),
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: true,
    },
  });

  const url = typeof config.url === "string" ? config.url.trim() : "";
  if (url) {
    mainWindow.loadURL(url).catch(() => {
      mainWindow.loadFile(path.join(__dirname, "setup.html"));
    });
  } else {
    mainWindow.loadFile(path.join(__dirname, "setup.html"));
  }

  mainWindow.webContents.setWindowOpenHandler(({ url: next }) => {
    shell.openExternal(next);
    return { action: "deny" };
  });
}

function uninstall() {
  const script = path.join(__dirname, "uninstall.ps1");
  if (!fs.existsSync(script)) {
    dialog.showErrorBox(APP_NAME, "Arquivo uninstall.ps1 não encontrado.");
    return;
  }
  const answer = dialog.showMessageBoxSync(mainWindow, {
    type: "warning",
    buttons: ["Cancelar", "Desinstalar"],
    defaultId: 0,
    cancelId: 0,
    title: "Desinstalar Mini Gestor",
    message: "Remover o Mini Gestor deste computador?",
    detail: "O atalho da área de trabalho e o registro do Windows serão apagados.",
  });
  if (answer !== 1) return;
  spawn(
    "powershell.exe",
    ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", script],
    { detached: true, stdio: "ignore" },
  ).unref();
  app.quit();
}

function buildMenu() {
  const template = [
    {
      label: "Arquivo",
      submenu: [
        {
          label: "Trocar endereço do app",
          click: () => mainWindow?.loadFile(path.join(__dirname, "setup.html")),
        },
        { type: "separator" },
        { label: "Sair", accelerator: "Alt+F4", click: () => app.quit() },
      ],
    },
    {
      label: "Exibir",
      submenu: [
        { role: "reload", label: "Recarregar" },
        { role: "toggleDevTools", label: "Ferramentas" },
        { type: "separator" },
        { role: "resetZoom", label: "Zoom normal" },
        { role: "zoomIn", label: "Aumentar" },
        { role: "zoomOut", label: "Diminuir" },
        { type: "separator" },
        { role: "togglefullscreen", label: "Tela cheia" },
      ],
    },
    {
      label: "Ajuda",
      submenu: [
        {
          label: "Desinstalar",
          click: uninstall,
        },
      ],
    },
  ];
  Menu.setApplicationMenu(Menu.buildFromTemplate(template));
}

ipcMain.handle("config:get", () => readConfig());
ipcMain.handle("config:set", (_event, next) => {
  const current = readConfig();
  const merged = { ...current, ...next };
  writeConfig(merged);
  return merged;
});
ipcMain.handle("config:open", async (_event, url) => {
  if (typeof url !== "string" || !/^https?:\/\//i.test(url)) {
    throw new Error("Endereço inválido");
  }
  try {
    await mainWindow.loadURL(url);
  } catch (error) {
    await mainWindow.loadFile(path.join(__dirname, "setup.html"));
    throw error;
  }
  const merged = { ...readConfig(), url };
  writeConfig(merged);
  return merged;
});

const gotLock = app.requestSingleInstanceLock();
if (!gotLock) {
  app.quit();
} else {
  app.on("second-instance", () => {
    if (!mainWindow) return;
    if (mainWindow.isMinimized()) mainWindow.restore();
    mainWindow.focus();
  });
  app.whenReady().then(() => {
    buildMenu();
    createWindow();
  });
  app.on("window-all-closed", () => app.quit());
}
