[Setup]
AppName=Fieldnotes agent
AppVersion={#AppVersion}
AppPublisher=Fieldnotes s.r.o.
DefaultDirName={autopf}\Fieldnotes Agent
PrivilegesRequired=lowest
ArchitecturesAllowed=x64
OutputDir=..\dist
OutputBaseFilename=fieldnotes-agent-setup
CloseApplications=yes

[Files]
Source: "..\target\release\fieldnotes-agent.exe"; DestDir: "{app}"; Flags: ignoreversion
