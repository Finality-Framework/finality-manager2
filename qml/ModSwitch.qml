import QtQuick
import QtQuick.Controls
import io.github.finalityframework.FinalityManager

Switch {
    id: control
    implicitWidth: 44
    implicitHeight: 24
    padding: 0

    indicator: Rectangle {
        x: control.leftPadding
        y: control.topPadding + (control.availableHeight - height) / 2
        width: 44
        height: 24
        radius: height / 2
        color: control.checked ? control.palette.highlight : control.palette.mid
        opacity: control.enabled ? 1 : 0.5

        Rectangle {
            x: control.checked ? parent.width - width - 3 : 3
            y: 3
            width: 18
            height: 18
            radius: height / 2
            color: control.checked ? control.palette.highlightedText : control.palette.buttonText
            Behavior on x {
                enabled: Manager.animations
                NumberAnimation { duration: 120 }
            }
        }
    }
    background: Item {}
    contentItem: Item {}
}
