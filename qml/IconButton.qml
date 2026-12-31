import QtQuick
import QtQuick.Controls
import QtQuick.Controls.impl
import io.github.finalityframework.FinalityManager

ToolButton {
    id: control
    property url iconSource
    property bool tintIcon: true
    property string hint: ""

    implicitWidth: 36
    implicitHeight: 36
    padding: 0

    Accessible.name: hint
    ToolTip.visible: hovered && hint !== ""
    ToolTip.text: hint
    ToolTip.delay: 650

    background: Rectangle {
        radius: width / 2
        color: control.down ? control.palette.mid
             : control.hovered ? control.palette.alternateBase
             : "transparent"
        opacity: control.enabled ? 1 : 0.5
    }
    contentItem: ColorImage {
        source: control.iconSource
        color: control.tintIcon ? control.palette.buttonText : "transparent"
        sourceSize: Qt.size(20, 20)
        fillMode: Image.PreserveAspectFit
        horizontalAlignment: Image.AlignHCenter
        verticalAlignment: Image.AlignVCenter
        opacity: control.enabled ? 1 : 0.45
    }
}
