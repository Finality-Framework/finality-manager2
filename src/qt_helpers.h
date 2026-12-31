#pragma once

#include <QString>

// Small platform integration helpers that are not exposed by cxx-qt-lib.
// Application logic, configuration, mods and playlists live in Rust.
QString finalitySettingGet(const QString &key, const QString &fallback);
bool finalitySettingHas(const QString &key);
void finalitySettingSet(const QString &key, const QString &value);
void finalitySettingRemove(const QString &key);
void finalitySettingSync();
bool finalityOpenPath(const QString &path);
bool finalityImageReadable(const QString &path);
void finalitySetLocale(const QString &locale);
void finalityConfigureApplication();
QString finalityFixedFontFamily();
QString finalityLocalFileUrl(const QString &path);
bool finalitySystemDark();
void finalityApplyColorScheme(int theme);
QString finalitySteamRegistryPaths();

QString finalityHttpGet(const QString &url, int timeoutMs);
bool finalityOpenUrl(const QString &url);
