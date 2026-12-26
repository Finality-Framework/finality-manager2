import QtQuick
import QtQuick.Layouts
import QtQuick.Effects

Item {
    id: sidebar
    required property Item backdrop
    required property url wallpaper
    required property bool dark
    property bool fluent: true
    default property alias controls: navigation.data
    implicitWidth: 220
    clip: true

    Image {
        id: wallpaperImage
        anchors.left: parent.left
        anchors.top: parent.top
        width: sidebar.backdrop.width
        height: sidebar.backdrop.height
        source: sidebar.wallpaper
        asynchronous: true
        fillMode: Image.PreserveAspectCrop
        visible: false
    }
    MultiEffect {
        anchors.fill: wallpaperImage
        source: wallpaperImage
        visible: wallpaperImage.status === Image.Ready
        blurEnabled: true
        blur: 1.0
        blurMax: 64
        saturation: -0.1
        autoPaddingEnabled: false
    }
    Rectangle {
        anchors.fill: parent
        color: sidebar.fluent
               ? (sidebar.dark ? "#cc202020" : "#d9f3f3f3")
               : (sidebar.dark ? "#cc171b23" : "#c9f5f7fa")
    }
    Image {
        anchors.fill: parent
        source: "qrc:/noise.png"
        fillMode: Image.Tile
        opacity: sidebar.fluent ? 0.55 : 1.0
    }
    Rectangle {
        anchors.right: parent.right
        width: 1
        height: parent.height
        color: sidebar.fluent
               ? (sidebar.dark ? "#26ffffff" : "#14000000")
               : (sidebar.dark ? "#36ffffff" : "#27000000")
    }
    ColumnLayout {
        id: navigation
        anchors.fill: parent
        anchors.margins: 12
        spacing: sidebar.fluent ? 4 : 6
    }
}
