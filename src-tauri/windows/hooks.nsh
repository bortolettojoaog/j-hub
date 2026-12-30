; Ganchos do instalador NSIS do J-HUB (tauri.conf.json > bundle.windows.nsis.installerHooks).

; Desinstalação de verdade, com alguém olhando (pelo setup ou por "Aplicativos instalados"):
; o J-HUB abre a tela "O que desinstalar?" (só o J-HUB, ou também as ferramentas).
; Fica de fora em silencioso (/S, usado pelo próprio J-HUB), passivo (/P) e atualização (/UPDATE).
; Saída diferente de 0 = o usuário cancelou: a desinstalação é abortada antes de apagar qualquer coisa.
!macro NSIS_HOOK_PREUNINSTALL
  ${IfNot} ${Silent}
  ${AndIf} $PassiveMode <> 1
  ${AndIf} $UpdateMode <> 1
  ${AndIf} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
    StrCpy $0 0
    ClearErrors
    ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --uninstall-wizard' $0
    ${IfNot} ${Errors}
    ${AndIf} $0 <> 0
      Abort
    ${EndIf}
  ${EndIf}
!macroend

; Dados do J-HUB (AppData, WebView, downloads temporários) saem junto, menos numa atualização.
!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    SetShellVarContext current
    RMDir /r "$APPDATA\${BUNDLEID}"
    RMDir /r "$LOCALAPPDATA\${BUNDLEID}"
    RMDir /r "$TEMP\j-hub"
  ${EndIf}
!macroend
