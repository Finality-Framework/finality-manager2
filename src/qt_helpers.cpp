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
#include <QSettings>
#include <QStyleHints>
#include <QTranslator>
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
    if (QFontDatabase::families().contains("Segoe UI"))
        QGuiApplication::setFont(QFont("Segoe UI", 10));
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
