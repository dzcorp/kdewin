import QtQuick
import org.kde.kirigami as Kirigami
import org.kde.plasma.components as PlasmaComponents3

// Borderless text-and-chevron button of the section headers ("Show all ›", "View: Grid ⌄"): Windows shows the
// standard button fill only under the pointer.
PlasmaComponents3.ToolButton {
    id: button

    property string glyph: "arrow-right"
    readonly property bool rtl: LayoutMirroring.enabled
    readonly property string effectiveGlyph: rtl
        ? (glyph === "arrow-right" ? "arrow-left" : glyph === "arrow-left" ? "arrow-right" : glyph)
        : glyph
    readonly property bool leadingGlyph: glyph === "arrow-left"

    implicitHeight: 32
    leftPadding: rtl ? 11 : 12
    rightPadding: rtl ? 12 : 11
    topPadding: 0
    bottomPadding: 0
    Accessible.name: text

    contentItem: Row {
        spacing: 8
        layoutDirection: (button.leadingGlyph !== button.rtl) ? Qt.RightToLeft : Qt.LeftToRight
        PlasmaComponents3.Label {
            anchors.verticalCenter: parent.verticalCenter
            text: button.text
            font.pixelSize: lt.typeBody[0]
        }
        Kirigami.Icon {
            anchors.verticalCenter: parent.verticalCenter
            roundToIconSize: false
            width: 12
            height: 12
            source: button.effectiveGlyph
            color: lt.textSecondary
            isMask: true
        }
    }
    background: Rectangle {
        radius: lt.radiusControl
        color: button.down ? lt.controlFillPressed : lt.controlFill
        border.width: button.visualFocus ? 2 : 0
        border.color: lt.focusOuter
        opacity: button.hovered || button.down || button.visualFocus ? 1 : 0
        Behavior on opacity { NumberAnimation { duration: lt.motionFasterMs } }
    }
}
