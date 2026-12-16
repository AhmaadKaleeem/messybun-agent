!macro NSIS_HOOK_PREINSTALL
  IfSilent +2 0
  MessageBox MB_OK|MB_ICONINFORMATION "Messy Bun includes its own copy of Node.js (with npm and npx). Plugins and MCP servers that need it use this copy.$\r$\n$\r$\nIt stays inside the Messy Bun folder. It does not change the Node.js on your computer."
!macroend
