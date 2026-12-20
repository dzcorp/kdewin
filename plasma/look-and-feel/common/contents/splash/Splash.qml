import QtCore
import QtQuick
import QtQuick.Shapes
import org.kde.ki18n
import org.kde.kirigami as Kirigami

// KSplash: plasmashell advances `stage` 1..6 (stage 6 exits the process before reaching QML).
Rectangle {
    id: root

    readonly property bool lightTheme: Qt.resolvedUrl(".").toString().indexOf("org.lumen.desktop.light") >= 0
    color: lightTheme ? "#f3f3f3" : "#000000"

    property int stage
    property bool shown: false

    LumenTokens { id: lt; reference: root.color }
    KI18nContext {
        id: l10n
        translationDomain: "kcm_lumen"
    }

    function maybeShow() {
        if (!shown && stage >= 2) {
            shown = true
            if (Kirigami.Units.longDuration > 0) {
                intro.start()
            } else {
                content.opacity = 1
            }
        }
    }

    Component.onCompleted: maybeShow()
    onStageChanged: {
        maybeShow()
        if (stage >= 5) {
            ringFade.start()
        }
    }

    Item {
        id: content
        anchors.fill: parent
        opacity: 0

        Image {
            id: wallpaper
            anchors.fill: parent
            source: StandardPaths.locate(
                StandardPaths.GenericDataLocation,
                root.lightTheme
                    ? "wallpapers/Lumen/contents/images/3840x2160.png"
                    : "wallpapers/Lumen/contents/images_dark/3840x2160.png"
            )
            sourceSize: Qt.size(
                Math.max(1, Math.ceil(width * Screen.devicePixelRatio)),
                Math.max(1, Math.ceil(height * Screen.devicePixelRatio))
            )
            fillMode: Image.PreserveAspectCrop
            asynchronous: true
            opacity: root.lightTheme ? 0.65 : 0.42
        }

        Column {
            anchors.centerIn: parent
            spacing: 28

            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                text: l10n.i18n("Welcome")
                color: lt.textPrimary
                font.family: lt.fontUiDisplay
                font.pixelSize: lt.typeTitle[0]
                font.weight: Font.DemiBold
            }

            // Win11 Fluent ProgressRing: same motion as the Plymouth boot ring (see boot.rs).
            Shape {
                id: ring
                anchors.horizontalCenter: parent.horizontalCenter
                width: lt.bootSpinSize
                height: lt.bootSpinSize
                preferredRendererType: Shape.CurveRenderer
                layer.enabled: rendererType === Shape.GeometryRenderer
                layer.samples: 4
                property real t: 0

                function ease(u) {
                    let s = u
                    for (let i = 0; i < 6; ++i) {
                        const x = ((1.6 * s - 1.8) * s + 1.2) * s
                        const dx = (4.8 * s - 3.6) * s + 1.2
                        s = Math.max(0, Math.min(1, s - (x - u) / dx))
                    }
                    return (3 - 2 * s) * s * s
                }

                readonly property real headAngle: t < 0.5
                    ? lt.bootSpinMinSweep + (lt.bootSpinMaxSweep - lt.bootSpinMinSweep) * ease(t * 2)
                    : lt.bootSpinMaxSweep + (360 + lt.bootSpinMinSweep - lt.bootSpinMaxSweep) * ease((t - 0.5) * 2)
                readonly property real tailAngle: t < 0.5 ? 0 : 360 * ease((t - 0.5) * 2)

                NumberAnimation on t {
                    from: 0
                    to: 1
                    duration: lt.bootSpinMs
                    loops: Animation.Infinite
                    running: (intro.running || content.opacity > 0) && Kirigami.Units.longDuration > 0
                }

                ShapePath {
                    fillColor: "transparent"
                    strokeColor: lt.accentFill
                    strokeWidth: lt.bootSpinStroke
                    capStyle: ShapePath.RoundCap
                    PathAngleArc {
                        centerX: ring.width / 2
                        centerY: ring.height / 2
                        radiusX: (ring.width - lt.bootSpinStroke) / 2 - 1
                        radiusY: (ring.height - lt.bootSpinStroke) / 2 - 1
                        startAngle: -90 + 360 * ring.t + ring.tailAngle
                        sweepAngle: ring.headAngle - ring.tailAngle
                    }
                }
            }
        }
    }

    OpacityAnimator {
        id: intro
        target: content
        from: 0
        to: 1
        duration: lt.motionNormalMs
        easing.type: lt.easingDecel
    }

    OpacityAnimator {
        id: ringFade
        target: ring
        to: 0
        duration: lt.motionFastMs
        easing.type: lt.easingAccel
    }
}
