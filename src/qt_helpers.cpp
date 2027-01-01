#include "qt_helpers.h"

#include <QCoreApplication>
#include <QDesktopServices>
#include <QDir>
#include <QFileInfo>
#include <QFont>
#include <QFontDatabase>
#include <QGuiApplication>
#include <QIcon>
#include <QImageReader>
#include <QLibraryInfo>
#include <QLocale>
#include <QEventLoop>
#include <QNetworkAccessManager>
#include <QNetworkReply>
#include <QNetworkRequest>
#include <QSettings>
#include <QStyleHints>
#include <QTranslator>
#include <QTimer>
#include <QUrl>

static QSettings appearanceSettings()
{
    return QSettings("Finality Framework", "Finality Manager Qt");
}

QString finalitySettingGet(const QString &key, const QString &fallback)
{
    return appearanceSettings().value(key, fallback).toString();
}

bool finalitySettingHas(const QString &key)
{
    return appearanceSettings().contains(key);
}

void finalitySettingSet(const QString &key, const QString &value)
{
    appearanceSettings().setValue(key, value);
}

void finalitySettingRemove(const QString &key)
{
    appearanceSettings().remove(key);
}

void finalitySettingSync()
{
    appearanceSettings().sync();
}

bool finalityOpenPath(const QString &path)
{
    return QDesktopServices::openUrl(QUrl::fromLocalFile(path));
}

bool finalityImageReadable(const QString &path)
{
    if (path.isEmpty())
        return false;
    QImageReader reader(path);
    reader.setAutoTransform(true);
    const QSize original = reader.size();
    const QSize limit(4096, 4096);
    if (original.width() > limit.width() || original.height() > limit.height())
        reader.setScaledSize(original.scaled(limit, Qt::KeepAspectRatio));
    return !reader.read().isNull();
}

void finalitySetLocale(const QString &locale)
{
    static QTranslator qtCatalog;
    QCoreApplication::removeTranslator(&qtCatalog);
    QLocale::setDefault(QLocale(locale));
    if (locale != "en" && qtCatalog.load(QLocale(locale), "qtbase", "_",
                                        QLibraryInfo::path(QLibraryInfo::TranslationsPath)))
        QCoreApplication::installTranslator(&qtCatalog);
}

void finalityConfigureApplication()
{
    if (auto *app = QGuiApplication::instance()) {
        Q_UNUSED(app);
        QGuiApplication::setWindowIcon(QIcon(":/logo.png"));
    }
#ifdef Q_OS_WIN
    const QStringList available = QFontDatabase::families();
    QStringList families;
    for (const QString &family : {"Segoe UI", "Microsoft YaHei UI", "Microsoft YaHei",
                                  "Noto Sans CJK SC", "Noto Sans SC"}) {
        if (available.contains(family))
            families.append(family);
    }
    if (!families.isEmpty()) {
        QFont font = QGuiApplication::font();
        font.setFamilies(families);
        font.setPointSize(10);
        QGuiApplication::setFont(font);
    }
#endif
}

QString finalityFixedFontFamily()
{
    return QFontDatabase::systemFont(QFontDatabase::FixedFont).family();
}

QString finalityLocalFileUrl(const QString &path)
{
    return QUrl::fromLocalFile(path).toString();
}

bool finalitySystemDark()
{
#if QT_VERSION >= QT_VERSION_CHECK(6, 5, 0)
    return QGuiApplication::styleHints()->colorScheme() == Qt::ColorScheme::Dark;
#else
    return false;
#endif
}

void finalityApplyColorScheme(int theme)
{
#if QT_VERSION >= QT_VERSION_CHECK(6, 8, 0)
    if (auto *hints = QGuiApplication::styleHints()) {
        if (theme == 1)
            hints->setColorScheme(Qt::ColorScheme::Light);
        else if (theme == 2)
            hints->setColorScheme(Qt::ColorScheme::Dark);
        else
            hints->setColorScheme(Qt::ColorScheme::Unknown);
    }
#else
    Q_UNUSED(theme);
#endif
}

QString finalitySteamRegistryPaths()
{
    QStringList roots;
#ifdef Q_OS_WIN
    for (const auto *key : {"HKEY_CURRENT_USER\\Software\\Valve\\Steam",
                            "HKEY_LOCAL_MACHINE\\Software\\WOW6432Node\\Valve\\Steam"}) {
        QSettings registry(key, QSettings::NativeFormat);
        const QString steamPath = registry.value("SteamPath").toString();
        const QString installPath = registry.value("InstallPath").toString();
        if (!steamPath.isEmpty())
            roots << steamPath;
        if (!installPath.isEmpty())
            roots << installPath;
    }
    const QString programFilesX86 = qEnvironmentVariable("ProgramFiles(x86)");
    if (!programFilesX86.isEmpty())
        roots << QDir(programFilesX86).filePath("Steam");
#endif
    return roots.join('\n');
}

QString finalityHttpGet(const QString &url, int timeoutMs)
{
    QNetworkAccessManager manager;
    QNetworkRequest request{QUrl(url)};
    request.setHeader(QNetworkRequest::UserAgentHeader,
                      QStringLiteral("Finality-Manager-Qt"));
    request.setAttribute(QNetworkRequest::RedirectPolicyAttribute,
                         QNetworkRequest::NoLessSafeRedirectPolicy);
    QNetworkReply *reply = manager.get(request);
    if (!reply)
        return {};

    QEventLoop loop;
    QTimer timer;
    timer.setSingleShot(true);
    QObject::connect(reply, &QNetworkReply::finished, &loop, &QEventLoop::quit);
    QObject::connect(&timer, &QTimer::timeout, &loop, &QEventLoop::quit);
    timer.start(timeoutMs > 0 ? timeoutMs : 8000);
    if (!reply->isFinished())
        loop.exec();
    timer.stop();

    QString body;
    if (reply->isFinished() && reply->error() == QNetworkReply::NoError) {
        const QVariant status =
            reply->attribute(QNetworkRequest::HttpStatusCodeAttribute);
        if (!status.isValid() || status.toInt() == 200)
            body = QString::fromUtf8(reply->readAll());
    }
    return body;
}

bool finalityOpenUrl(const QString &url)
{
    return QDesktopServices::openUrl(QUrl(url));
}
