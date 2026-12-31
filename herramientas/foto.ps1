# Una foto de la pantalla entera: foto.ps1 <salida.png>
param([string]$Salida)
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$medida = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
$foto = New-Object System.Drawing.Bitmap $medida.Width, $medida.Height
[System.Drawing.Graphics]::FromImage($foto).CopyFromScreen(0, 0, 0, 0, $foto.Size)
$foto.Save($Salida)
