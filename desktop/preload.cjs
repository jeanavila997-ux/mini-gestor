const { contextBridge, ipcRenderer } = require("electron");

contextBridge.exposeInMainWorld("miniGestor", {
  getConfig: () => ipcRenderer.invoke("config:get"),
  setConfig: (next) => ipcRenderer.invoke("config:set", next),
  open: (url) => ipcRenderer.invoke("config:open", url),
});
