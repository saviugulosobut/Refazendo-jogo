#!/usr/bin/env python3
"""Aplica a camada de desempenho sobre o fonte já com o patch bloco-leve."""
import pathlib
import shutil
import sys

project = pathlib.Path(__file__).resolve().parent.parent
source = pathlib.Path(sys.argv[1])
marker = source / ".bloco-desempenho"
base = "ZalithLauncher/src/main/java/com/movtery/zalithlauncher/"

# Arquivos novos são sempre atualizados.
shutil.copytree(project / "overlay", source, dirs_exist_ok=True)
if marker.exists():
    sys.exit(0)


def replace(path, old, new, count=1):
    file = source / (base + path)
    text = file.read_text(encoding="utf-8")
    found = text.count(old)
    if found != count:
        sys.exit(f"{path}: esperava {count} de {old!r}, achou {found}")
    file.write_text(text.replace(old, new), encoding="utf-8")


profile = "game/launch/Bloco26Profile.kt"
replace(profile,
        "internal fun applyBlocoLightProfile(gameDir: File, dataVersion: Int?) {",
        "internal fun applyBlocoLightProfile(\n    gameDir: File,\n    dataVersion: Int?,\n"
        "    overrides: Map<String, String> = emptyMap()\n) {\n    val applied = lightOptions + overrides")
replace(profile, "it.substringBefore(':') !in lightOptions", "it.substringBefore(':') !in applied")
replace(profile, "lightOptions.map {", "applied.map {")

screen = "ui/screens/content/versions/VersionConfigScreen.kt"
text = (source / (base + screen)).read_text(encoding="utf-8")
start = text.index("            val isBloco26 = ")
end = text.index("            AnimatedItem { ctx ->\n                VersionConfigs(")
panel = """            AnimatedItem { ctx ->
                BlocoPerformancePanel(
                    modifier = Modifier.animated(ctx),
                    enabled = stateful.isolationType == config.isolationType,
                    version = version,
                    stateful = stateful
                )
            }
"""
(source / (base + screen)).write_text(text[:start] + panel + text[end:], encoding="utf-8")

# MobileGlues como padrão: Krypton Wrapper quebra com Sodium recente.
replace("game/version/installed/Version.kt",
        """            if (versionInfo?.minecraftVersion == "26.4") {
                MobileGluesRenderer.getUniqueIdentifier()
            } else \"\"
""",
        """            MobileGluesRenderer.getUniqueIdentifier()
""")

theme = "ui/theme/Theme.kt"
replace(theme, "ColorThemeType.EMBERMIRE -> embermireDark", "ColorThemeType.EMBERMIRE -> blocoRedScheme")
replace(theme, "ColorThemeType.EMBERMIRE -> embermireLight", "ColorThemeType.EMBERMIRE -> blocoRedScheme")

settings = "setting/LauncherSettings.kt"
replace(settings,
        """        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) ColorThemeType.DYNAMIC
        else ColorThemeType.EMBERMIRE
""",
        """        ColorThemeType.EMBERMIRE
""")
replace(settings, 'enumSetting("launcherDarkMode", DarkMode.FollowSystem)',
        'enumSetting("launcherDarkMode", DarkMode.Enable)')

replace("ui/theme/NativeThemeUtils.kt",
        "ColorThemeType.EMBERMIRE -> if (darkTheme) 0xFFFFB598.toInt() else 0xFFA63A17.toInt()",
        "ColorThemeType.EMBERMIRE -> 0xFFB3141B.toInt()")

marker.touch()
