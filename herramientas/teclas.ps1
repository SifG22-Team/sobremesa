# Pulsa esas teclas en la ventana del juego: teclas.ps1 '{F10}' '{RIGHT}'
$mando = New-Object -ComObject WScript.Shell
if (!$mando.AppActivate('Sobremesa')) { throw 'no encuentro la ventana' }
Start-Sleep -Milliseconds 400
foreach ($tecla in $args) { $mando.SendKeys($tecla); Start-Sleep -Milliseconds 300 }
