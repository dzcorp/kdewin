#include "lumenwindowmaterial.h"
#include "lumenconfig.h"

#include <KWindowEffects>

#include <QAbstractScrollArea>
#include <QCoreApplication>
#include <QDialog>
#include <QDockWidget>
#include <QEvent>
#include <QGuiApplication>
#include <QMainWindow>
#include <QMdiSubWindow>
#include <QPaintEvent>
#include <QPainter>
#include <QWidget>
#include <QWindow>

namespace Lumen
{
WindowMaterial::WindowMaterial(QObject *parent)
    : QObject(parent)
{
}

// QWidget::setVisible() creates the native window before the style polishes it. A raster window that is not mapped yet
// can be recreated with an alpha channel; X11 clients may already hold its window id, so only on Wayland.
static bool canHaveAlpha(const QWidget *w)
{
    if (!w->testAttribute(Qt::WA_WState_Created)) {
        return true;
    }
    const QWindow *win = w->windowHandle();
    if (!win) {
        return false;
    }
    if (win->format().hasAlpha()) {
        return true;
    }
    return win->surfaceType() == QSurface::RasterSurface && !win->isVisible() && QGuiApplication::platformName().startsWith(QLatin1String("wayland"));
}

bool WindowMaterial::eligible(const QWidget *w)
{
    if (!w->isWindow() || !canHaveAlpha(w) || w->testAttribute(Qt::WA_TranslucentBackground)
        || w->testAttribute(Qt::WA_NoSystemBackground) || w->windowFlags().testFlag(Qt::FramelessWindowHint)) {
        return false;
    }
    const Qt::WindowType type = w->windowType();
    if (type != Qt::Window && type != Qt::Dialog) {
        return false;
    }
    if (!qobject_cast<const QMainWindow *>(w) && !qobject_cast<const QDialog *>(w)) {
        return false;
    }
    const Config &cfg = Config::get();
    return cfg.translucentWindows && !cfg.opaqueApps.contains(QCoreApplication::applicationName(), Qt::CaseInsensitive);
}

void WindowMaterial::registerWidget(QWidget *w)
{
    if (m_windows.contains(w) || !eligible(w)) {
        return;
    }
    if (QWindow *win = w->windowHandle(); win && w->testAttribute(Qt::WA_WState_Created) && !win->format().hasAlpha()) {
        win->destroy(); // recreated with alpha when shown (see canHaveAlpha)
    }
    w->setAttribute(Qt::WA_TranslucentBackground);
    w->installEventFilter(this);
    const QMetaObject::Connection conn = connect(w, &QObject::destroyed, this, [this, w] {
        m_windows.remove(w);
    });
    m_windows.insert(w, conn);
    if (w->isVisible()) {
        clearWindowFills(w);
        updateBlur(w);
        w->update();
    }
}

void WindowMaterial::unregisterWidget(QWidget *w)
{
    auto it = m_windows.find(w);
    if (it == m_windows.end()) {
        return;
    }
    disconnect(it.value());
    m_windows.erase(it);
    w->removeEventFilter(this);
    if (QWindow *win = w->windowHandle()) {
        KWindowEffects::enableBlurBehind(win, false);
    }
    w->setAttribute(Qt::WA_TranslucentBackground, false);
    w->setAttribute(Qt::WA_NoSystemBackground, false);
    w->update();
}

void WindowMaterial::updateBlur(QWidget *w)
{
    if (QWindow *win = w->windowHandle()) {
        KWindowEffects::enableBlurBehind(win, Config::get().materials && Config::get().translucentWindows);
    }
}

// Containers that repaint the window color over the material (stacked pages, scroll area viewports).
// Walk manually so separate child windows (QDialog, QMenu, floating docks) are never touched.
void WindowMaterial::clearWindowFills(QWidget *w)
{
    const QColor window = w->palette().color(QPalette::Window);
    QList<QWidget *> stack;
    for (QObject *child : w->children()) {
        if (auto *cw = qobject_cast<QWidget *>(child)) {
            stack.append(cw);
        }
    }
    while (!stack.isEmpty()) {
        QWidget *c = stack.takeLast();
        if (c->isWindow()) {
            continue;
        }
        const bool keepOwnFill = c->testAttribute(Qt::WA_StyledBackground)
            || qobject_cast<QMdiSubWindow *>(c)
            || qobject_cast<QDockWidget *>(c);
        if (!keepOwnFill && c->autoFillBackground() && c->backgroundRole() == QPalette::Window
            && c->palette().color(QPalette::Window) == window) {
            c->setAutoFillBackground(false);
        }
        if (auto *area = qobject_cast<QAbstractScrollArea *>(c)) {
            QWidget *vp = area->viewport();
            if (vp && !vp->testAttribute(Qt::WA_StyledBackground) && vp->backgroundRole() == QPalette::Window
                && vp->palette().color(QPalette::Window) == window) {
                vp->setAutoFillBackground(false);
            }
        }
        for (QObject *child : c->children()) {
            if (auto *cw = qobject_cast<QWidget *>(child)) {
                stack.append(cw);
            }
        }
    }
}

bool WindowMaterial::eventFilter(QObject *o, QEvent *e)
{
    auto *w = static_cast<QWidget *>(o);
    if (e->type() == QEvent::ParentChange) {
        if (!w->isWindow()) {
            unregisterWidget(w);
        }
        return false;
    }
    if (!w->isWindow()) {
        return false;
    }
    switch (e->type()) {
    case QEvent::Paint: {
        // Like Windows 11: Mica only while active; inactive windows and missing materials get a solid background.
        QColor fill = w->palette().color(QPalette::Window);
        const Config &cfg = Config::get();
        const bool mica = cfg.materials && cfg.translucentWindows && w->isActiveWindow() && KWindowEffects::isEffectAvailable(KWindowEffects::BlurBehind);
        fill.setAlpha(mica ? cfg.windowOpacity * 255 / 100 : 255);
        QPainter p(w);
        p.setCompositionMode(QPainter::CompositionMode_Source);
        p.fillRect(static_cast<QPaintEvent *>(e)->rect(), fill);
        break;
    }
    case QEvent::Show:
        clearWindowFills(w);
        updateBlur(w);
        break;
    case QEvent::WinIdChange:
        updateBlur(w);
        break;
    case QEvent::StyleChange:
        updateBlur(w);
        w->update();
        break;
    case QEvent::WindowActivate:
    case QEvent::WindowDeactivate:
        w->update();
        break;
    default:
        break;
    }
    return false;
}
}
