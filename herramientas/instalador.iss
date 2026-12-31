; El instalador de Windows, con Inno Setup. Uno solo para Intel, AMD y ARM.
;   ISCC /DVersion=0.3.0 /DListo=<carpeta con sobremesa-windows-x64.exe y sobremesa-windows-arm64.exe> herramientas\instalador.iss
; Instala solo para quien lo abre, sin pedir administrador: así Sobremesa puede actualizarse a sí misma.

#define Clave "0556A41A-D0E5-414B-9E3C-BD18421F91B7"
#define Marca "..\app\recursos\marca"

[Setup]
AppId={{{#Clave}}
AppName=Sobremesa
AppVersion={#Version}
AppVerName=Sobremesa {#Version}
AppPublisher=SifG22
AppPublisherURL=https://github.com/SifG22-Team/sobremesa
AppSupportURL=https://github.com/SifG22-Team/sobremesa/issues
VersionInfoVersion={#Version}
VersionInfoDescription=Instalador de Sobremesa
DefaultDirName={autopf}\Sobremesa
PrivilegesRequired=lowest
MinVersion=10.0
ArchitecturesAllowed=x64compatible or arm64
ArchitecturesInstallIn64BitMode=x64compatible or arm64
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=yes
CloseApplications=no
ShowLanguageDialog=no
LanguageDetectionMethod=uilanguage
WizardStyle=modern
SetupIconFile={#Marca}\sobremesa.ico
WizardSmallImageFile={#Marca}\instalador.bmp
UninstallDisplayIcon={app}\Sobremesa.exe
UninstallDisplayName=Sobremesa
Compression=lzma2/max
SolidCompression=yes
OutputDir={#Listo}
OutputBaseFilename=Sobremesa-Setup

[Languages]
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
es.BorrarMarcas=¿Borrar también tus marcas, tus ajustes y la partida a medias?
en.BorrarMarcas=Also delete your statistics, settings and unfinished game?

[Tasks]
Name: "escritorio"; Description: "{cm:CreateDesktopIcon}"

[Files]
Source: "{#Listo}\sobremesa-windows-arm64.exe"; DestDir: "{app}"; DestName: "Sobremesa.exe"; Check: IsArm64; Flags: ignoreversion
Source: "{#Listo}\sobremesa-windows-x64.exe"; DestDir: "{app}"; DestName: "Sobremesa.exe"; Check: not IsArm64; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Sobremesa"; Filename: "{app}\Sobremesa.exe"
Name: "{autodesktop}\Sobremesa"; Filename: "{app}\Sobremesa.exe"; Tasks: escritorio

[Run]
Filename: "{app}\Sobremesa.exe"; Description: "{cm:LaunchProgram,Sobremesa}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
Type: files; Name: "{app}\Sobremesa-nueva.exe"
Type: files; Name: "{app}\Sobremesa-anterior.exe"
Type: files; Name: "{app}\.sobremesa-prueba"
Type: filesandordirs; Name: "{userappdata}\Sobremesa\nueva"
Type: files; Name: "{userappdata}\Sobremesa\abierta"

[Code]
{ Primero por las buenas, para que guarde la partida. }
procedure CerrarSobremesa;
var
  Codigo, Veces: Integer;
begin
  for Veces := 1 to 8 do
  begin
    Exec(ExpandConstant('{sys}\taskkill.exe'), '/IM Sobremesa.exe', '', SW_HIDE, ewWaitUntilTerminated, Codigo);
    if Codigo <> 0 then
      Exit;
    Sleep(400);
  end;
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /IM Sobremesa.exe', '', SW_HIDE, ewWaitUntilTerminated, Codigo);
  Sleep(400);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  CerrarSobremesa;
  Result := '';
end;

procedure CurUninstallStepChanged(Paso: TUninstallStep);
begin
  if Paso = usUninstall then
    CerrarSobremesa;
  if (Paso = usPostUninstall) and not UninstallSilent then
    if DirExists(ExpandConstant('{userappdata}\Sobremesa')) then
      if MsgBox(CustomMessage('BorrarMarcas'), mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
        DelTree(ExpandConstant('{userappdata}\Sobremesa'), True, True, True);
end;
