' Autostart entry: silently launch boot-her.cmd (server + observatory + AYANE body)
Set ws = CreateObject("Wscript.Shell")
ws.CurrentDirectory = "D:\game\game\Life"
ws.Run """D:\game\game\Life\boot-her.cmd""", 0, False
