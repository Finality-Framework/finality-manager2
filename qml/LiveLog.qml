import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

ApplicationWindow {
    id: dialog
    required property var shell
    property string instanceName
    width: 800
    height: 480
    minimumWidth: 440
    minimumHeight: 250
    title: shell.trKey("log.title") + " · " + instanceName
    color: shell.palette.window
    palette: shell.palette
    visible: false
    onClosing: shell.backend.stop_process()

    function openLog(name, autoOpen) {
        instanceName = name
        output.clear()
        if (!autoOpen)
            return
        show()
        raise()
        requestActivate()
    }

    function appendOutput(text) {
        if (!text)
            return
        const previousX = flick.contentX
        const previousY = flick.contentY
        output.insert(output.length, text)
        if (output.length > 480000) {
            const cutoff = output.text.indexOf("\n", output.length - 400000)
            output.remove(0, cutoff >= 0 ? cutoff + 1 : output.length - 400000)
        }
        if (autoScroll.checked)
            flick.contentY = Math.max(0, flick.contentHeight - flick.height)
        else
            flick.contentY = Math.min(previousY, Math.max(0, flick.contentHeight - flick.height))
        flick.contentX = previousX
    }

    function showNotice(message) {
        notice.message = message
        notice.open()
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 12
        Rectangle {
            Layout.fillWidth: true
            Layout.fillHeight: true
            color: dialog.palette.base
            border.color: dialog.palette.mid
            radius: dialog.shell.fluentStyle ? 6 : 4
            Flickable {
                id: flick
                anchors.fill: parent
                anchors.margins: 1
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                ScrollBar.vertical: ScrollBar {}
                ScrollBar.horizontal: ScrollBar {}
                TextArea.flickable: TextArea {
                    id: output
                    readOnly: true
                    selectByMouse: true
                    font.family: dialog.shell.backend.fixed_font_family
                    font.pointSize: 10
                    wrapMode: TextEdit.NoWrap
                    textFormat: TextEdit.PlainText
                }
            }
        }
        RowLayout {
            CheckBox { id: autoScroll; checked: true; text: dialog.shell.trKey("button.auto_scroll") }
            Item { Layout.fillWidth: true }
            ActionButton {
                text: dialog.shell.trKey("button.terminate_short")
                enabled: dialog.shell.backend.running
                onClicked: terminate.open()
            }
        }
    }
    Dialog {
        id: terminate
        anchors.centerIn: parent
        width: Math.min(420, dialog.width - 32)
        title: dialog.shell.trKey("button.terminate_short")
        modal: true
        contentItem: Label {
            width: terminate.width - terminate.leftPadding - terminate.rightPadding
            text: dialog.shell.trKey("dialog.terminate")
            textFormat: Text.PlainText
            wrapMode: Text.WrapAnywhere
        }
        onAccepted: dialog.shell.backend.stop_process()
        footer: DialogButtonBox {
            Button { text: dialog.shell.trKey("button.terminate_short"); DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole }
            Button { text: dialog.shell.trKey("button.cancel"); DialogButtonBox.buttonRole: DialogButtonBox.RejectRole }
        }
    }
    Dialog {
        id: notice
        property string message
        anchors.centerIn: parent
        title: dialog.title
        modal: true
        width: Math.min(460, dialog.width - 32)
        contentItem: Label {
            width: notice.width - notice.leftPadding - notice.rightPadding
            text: notice.message
            textFormat: Text.PlainText
            wrapMode: Text.WrapAnywhere
        }
        footer: DialogButtonBox {
            Button { text: dialog.shell.trKey("button.ok"); DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole }
        }
    }
}
