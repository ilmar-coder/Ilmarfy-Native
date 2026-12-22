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
CloseApplications=no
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
// Fecha o Ilmarfy antes de trocar o .exe. Na atualização pelo app ele já está saindo sozinho;
// aqui também vale para quem roda o instalador com o app aberto. O Windows não consegue
// fechá-lo pelo caminho padrão (CloseApplications), então pede e, se preciso, força.
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Code: Integer;
begin
  if WizardSilent then
    Sleep(1000);
  if Exec(ExpandConstant('{sys}\taskkill.exe'), '/IM Ilmarfy.exe', '', SW_HIDE, ewWaitUntilTerminated, Code) and (Code = 0) then
  begin
    Sleep(3000);
    Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /IM Ilmarfy.exe', '', SW_HIDE, ewWaitUntilTerminated, Code);
    Sleep(500);
  end;
  Result := '';
end;
