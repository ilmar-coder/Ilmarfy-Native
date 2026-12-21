; Instalador do Ilmarfy para Windows (Inno Setup 6). Gerado no GitHub Actions:
;   iscc /DVersion=X.Y.Z desktop\ilmarfy.iss
; Instala só para o usuário atual: não pede senha de administrador.
#ifndef Version
  #define Version "0.0.0"
#endif

[Setup]
; Não mude o AppId: é por ele que a atualização encontra a instalação anterior
AppId={{8B0B1F5E-6D0F-4E0B-9C43-1A6E3F2D7C51}
AppName=Ilmarfy
AppVersion={#Version}
AppPublisher=Ilmar
DefaultDirName={localappdata}\Programs\Ilmarfy
DisableProgramGroupPage=yes
DisableDirPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
OutputDir=..\dist
OutputBaseFilename=Ilmarfy-windows-x64-setup
SetupIconFile=..\crates\ilmarfy-desktop\packaging\ilmarfy.ico
UninstallDisplayIcon={app}\Ilmarfy.exe
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "ptbr"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"

[Tasks]
Name: "desktopicon"; Description: "Criar atalho na Área de Trabalho"

[Files]
Source: "..\target.nosync\release\ilmarfy-desktop.exe"; DestDir: "{app}"; DestName: "Ilmarfy.exe"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Ilmarfy"; Filename: "{app}\Ilmarfy.exe"
Name: "{autodesktop}\Ilmarfy"; Filename: "{app}\Ilmarfy.exe"; Tasks: desktopicon

[Run]
; Sem "skipifsilent": na atualização pelo app (silenciosa) a versão nova também abre sozinha
Filename: "{app}\Ilmarfy.exe"; Description: "Abrir o Ilmarfy"; Flags: nowait postinstall

[Code]
function InitializeSetup(): Boolean;
begin
  // Atualização pelo app: dá tempo de ele fechar antes de trocar o .exe
  if WizardSilent then
    Sleep(1500);
  Result := True;
end;
