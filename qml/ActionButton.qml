import QtQuick
import QtQuick.Controls
import QtQuick.Controls.impl
import io.github.finalityframework.FinalityManager

Button {
    id: control
    readonly property bool fluentStyle: Manager.fluent_style
    property bool primary: false
    property bool quiet: false
    property bool destructive: false
    property bool alignLeft: false
    property bool selected: false
    property url iconSource
    property bool tintIcon: true
    property string hint: ""

    readonly property bool accent: primary || selected
    readonly property color accentTextColor: Application.styleHints.colorScheme === Qt.Dark ? "black" : "white"
    readonly property color dangerColor: Application.styleHints.colorScheme === Qt.Dark ? "#ff99a4" : "#c42b1c"
    readonly property color contentColor: fluentStyle
                                      ? (destructive && !accent ? dangerColor
                                         : accent ? accentTextColor
                                         : palette.buttonText)
                                      : (destructive ? "white"
                                         : primary ? palette.highlightedText
                                         : palette.buttonText)

    Accessible.name: hint || text
    ToolTip.visible: hovered && hint !== ""
    ToolTip.text: hint
    ToolTip.delay: 650

    implicitHeight: fluentStyle ? 36 : 38
    leftPadding: fluentStyle ? 12 : 14
    rightPadding: fluentStyle ? 12 : 14
    highlighted: accent
    flat: quiet || destructive
    icon.source: fluentStyle ? iconSource : ""
    icon.color: fluentStyle && tintIcon ? contentColor : "transparent"

    contentItem: Item {
        implicitHeight: caption.implicitHeight
        implicitWidth: caption.implicitWidth + (buttonIcon.visible ? (control.fluentStyle ? 26 : 34) : 0)
        ColorImage {
            id: buttonIcon
            visible: control.iconSource.toString() !== ""
            source: control.iconSource
            color: control.tintIcon ? control.contentColor : "transparent"
            opacity: control.enabled ? 1 : 0.5
            anchors.left: parent.left
            anchors.verticalCenter: parent.verticalCenter
            width: control.fluentStyle ? 18 : 24
            height: control.fluentStyle ? 18 : 24
            fillMode: Image.PreserveAspectFit
        }
        Text {
            id: caption
            anchors.fill: parent
            anchors.leftMargin: buttonIcon.visible ? (control.fluentStyle ? 26 : 34) : 0
            text: control.text
            font: control.font
            color: control.contentColor
            opacity: control.enabled ? 1 : 0.5
            horizontalAlignment: control.alignLeft ? Text.AlignLeft : Text.AlignHCenter
            verticalAlignment: Text.AlignVCenter
            elide: Text.ElideRight
            textFormat: Text.PlainText
        }
    }

    // FluentWinUI3 supplies its own button background. On Linux the Basic
    // fallback restores the custom framing used before the Rust rewrite.
    Component {
        id: fallbackBackground
        Rectangle {
            radius: 4
            color: control.destructive ? (control.down ? "#801d25" : control.hovered ? "#a9252f" : "#b92e39")
                  : control.primary ? control.palette.highlight
                  : control.down || control.selected ? control.palette.mid
                  : control.hovered ? control.palette.alternateBase
                  : control.quiet ? "transparent" : control.palette.button
            opacity: control.enabled ? (control.primary && control.down ? 0.78 : 1) : 0.55
            border.color: control.destructive ? "#ffafb3" : control.palette.mid
            border.width: control.activeFocus || (!control.quiet && !control.primary && !control.destructive) ? 1 : 0
        }
    }
    Component.onCompleted: {
        if (!fluentStyle)
            background = fallbackBackground.createObject(control)
    }
}
