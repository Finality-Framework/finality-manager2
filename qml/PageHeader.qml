import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

RowLayout {
    id: header
    required property var shell
    property string title: ""
    spacing: header.shell.fluentStyle ? 12 : 16

    ActionButton {
        text: "←"
        hint: header.shell.trKey("navigation.back")
        font.pixelSize: 20
        quiet: true
        Layout.preferredWidth: header.shell.fluentStyle ? 44 : 48
        onClicked: header.shell.goHome()
    }
    Label {
        text: header.title
        textFormat: Text.PlainText
        font.pixelSize: header.shell.fluentStyle ? 24 : 23
        font.weight: Font.DemiBold
        elide: Text.ElideRight
        Layout.fillWidth: true
    }
}
