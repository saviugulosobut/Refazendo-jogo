package com.movtery.zalithlauncher.game.launch

/** Perfis pensados para o Moto G14 (Unisoc T616, Mali-G57 MP1). */
enum class BlocoProfile(
    val label: String,
    val resolution: Int,
    val options: Map<String, String>
) {
    // As opções base de applyBlocoLightProfile já são as mínimas.
    BATATA("Batata", 35, mapOf("renderDistance" to "2", "maxFps" to "60")),
    EQUILIBRADO(
        "Equilibrado", 55, mapOf(
            "renderDistance" to "4",
            "viewDistance" to "2",
            "particles" to "1",
            "entityDistanceScaling" to "0.75",
            "mipmapLevels" to "1",
            "maxFps" to "60"
        )
    ),
    BONITO(
        "Bonito", 75, mapOf(
            "renderDistance" to "6",
            "viewDistance" to "1",
            "particles" to "0",
            "entityDistanceScaling" to "1.0",
            "entityShadows" to "true",
            "mipmapLevels" to "4",
            "biomeBlendRadius" to "2",
            "ao" to "true",
            "cutoutLeaves" to "true",
            "renderClouds" to "\"fast\"",
            "clouds" to "true",
            "graphicsMode" to "1",
            "fancyGraphics" to "true",
            "maxFps" to "60"
        )
    )
}

/** RAM máxima do jogo em MB. Aparelhos de 4 GB informam menos de 4608 MB. */
fun blocoHeapMb(deviceRamMb: Long, profile: BlocoProfile): Int {
    val small = deviceRamMb < 4608
    return when (profile) {
        BlocoProfile.BATATA -> if (small) 1024 else 1536
        BlocoProfile.EQUILIBRADO -> if (small) 1280 else 2048
        BlocoProfile.BONITO -> if (small) 1536 else 2560
    }
}

/** Argumentos válidos do Java 8 ao 25. O T616 tem só 2 núcleos fortes. */
const val BLOCO_JVM_ARGS = "-XX:+UseG1GC -XX:MaxGCPauseMillis=40 -XX:ParallelGCThreads=3 " +
    "-XX:ConcGCThreads=1 -XX:+ParallelRefProcEnabled -XX:+DisableExplicitGC " +
    "-XX:+UnlockExperimentalVMOptions -XX:G1NewSizePercent=20"

/** Mantém argumentos escritos pela pessoa. */
fun blocoJvmArgs(versionArgs: String, globalArgs: String): String = when {
    versionArgs == BLOCO_JVM_ARGS -> versionArgs
    versionArgs.isBlank() && globalArgs.isBlank() -> BLOCO_JVM_ARGS
    else -> versionArgs
}
