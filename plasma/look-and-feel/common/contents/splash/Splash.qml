import QtCore
import QtQuick
import QtQuick.Shapes
import org.kde.ki18n

// KSplash: plasmashell advances `stage` 1..6; fade out once the desktop is ready.
Rectangle {
    id: root
    color: "#000000"

    property int stage

    LumenTokens { id: lt; reference: root.color }
    KLocalizedQmlContext {
        id: l10n
        translationDomain: "kcm_lumen"
    }

    onStageChanged: {
        if (stage === 2) {
            intro.start()
        } else if (stage === 6) {
            outro.start()
        }
    }

    Item {
        id: content
        anchors.fill: parent
        opacity: 0

        Image {
            id: wallpaper
            anchors.fill: parent
            source: StandardPaths.locate(StandardPaths.GenericDataLocation, "wallpapers/Lumen/contents/images_dark/3840x2160.png")
            fillMode: Image.PreserveAspectCrop
            asynchronous: true
            opacity: 0.42
        }

        Column {
            anchors.centerIn: parent
            spacing: 28

            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                text: l10n.i18n("Welcome")
                color: "#ffffff"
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
                    running: content.opacity > 0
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
        id: outro
        target: root
        from: 1
        to: 0
        duration: lt.motionSlowMs
        easing.type: lt.easingAccel
    }
}
