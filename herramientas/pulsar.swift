// Un clic dentro de la ventana del juego, en puntos desde su esquina de arriba a la izquierda: pulsar.swift 210 20
import CoreGraphics
import Foundation

let lista = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as! [[String: Any]]
let mias = lista.filter { ($0[kCGWindowOwnerName as String] as? String)?.lowercased() == "sobremesa" }
guard let caja = mias.compactMap({ CGRect(dictionaryRepresentation: $0[kCGWindowBounds as String] as! CFDictionary) }).max(by: { $0.width < $1.width })
else { print("no encuentro la ventana"); exit(1) }
let en = CGPoint(x: caja.minX + Double(CommandLine.arguments[1])!, y: caja.minY + Double(CommandLine.arguments[2])!)
print("ventana \(caja), clic en \(en)")
for tipo in [CGEventType.mouseMoved, .leftMouseDown, .leftMouseUp] {
    CGEvent(mouseEventSource: nil, mouseType: tipo, mouseCursorPosition: en, mouseButton: .left)?.post(tap: .cghidEventTap)
    usleep(200_000)
}
