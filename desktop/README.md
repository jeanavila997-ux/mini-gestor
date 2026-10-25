# Mini Gestor no desktop

Janela nativa do Mini Gestor com Electron. O instalador cria o atalho, o registro no Windows e o desinstalador.

## Instalar no Windows

1. Instale o Node.js 20+ se ainda não tiver.
2. Copie esta pasta para o PC.
3. Clique direito em `install.ps1` e escolha **Executar com PowerShell**.
4. Abra o atalho **Mini Gestor** na área de trabalho.

Na primeira abertura, cole o endereço do app (o link publicado, ou `http://127.0.0.1:8080` se o servidor local estiver rodando).

## Desinstalar

- Menu do app: **Ajuda > Desinstalar**
- Ou **Configurações > Aplicativos > Mini Gestor > Desinstalar**
- Ou rode `uninstall.ps1`

## Gerar o Setup.exe (NSIS)

No Windows, dentro desta pasta:

```powershell
npm install
npm run dist:win
```

O arquivo sai em `dist/MiniGestor-1.0.0-Setup.exe`. Esse instalador já inclui desinstalador, atalho da área de trabalho e atalho do menu Iniciar.
