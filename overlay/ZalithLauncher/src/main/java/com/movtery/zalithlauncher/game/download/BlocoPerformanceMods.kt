package com.movtery.zalithlauncher.game.download

import com.google.gson.JsonObject
import com.google.gson.JsonParser
import com.movtery.zalithlauncher.path.DOWNLOAD_OKHTTP_CLIENT
import okhttp3.HttpUrl.Companion.toHttpUrl
import okhttp3.Request
import java.io.File
import java.security.MessageDigest
import java.util.zip.ZipFile

private const val API = "https://api.modrinth.com/v2"

/** Slug no Modrinth e id do mod dentro do fabric.mod.json. */
internal val performanceMods = listOf(
    "sodium" to "sodium",
    "lithium" to "lithium",
    "ferrite-core" to "ferritecore",
    "entityculling" to "entityculling",
    "immediatelyfast" to "immediatelyfast"
)

data class BlocoModsReport(
    val installed: List<String>,
    val present: List<String>,
    val skipped: List<String>
) {
    fun text(): String = buildString {
        if (installed.isNotEmpty()) appendLine("Instalados: " + installed.joinToString())
        if (present.isNotEmpty()) appendLine("Já existiam: " + present.joinToString())
        if (skipped.isNotEmpty()) appendLine("Pulados: " + skipped.joinToString())
    }.trim()
}

/** Sodium 26.x tem falhas de shader conhecidas em Mali-G57. */
internal fun sodiumBlocked(minecraft: String): Boolean =
    (minecraft.substringBefore('.').toIntOrNull() ?: 0) >= 26

/** A API devolve do mais novo para o mais antigo. Prefere versão estável. */
internal fun pickModVersion(json: String): JsonObject? {
    val all = JsonParser.parseString(json).asJsonArray.map { it.asJsonObject }
    return all.firstOrNull { it.get("version_type")?.asString == "release" } ?: all.firstOrNull()
}

private fun get(url: String): ByteArray =
    DOWNLOAD_OKHTTP_CLIENT.newCall(Request.Builder().url(url).build()).execute().use { response ->
        check(response.isSuccessful) { "Modrinth respondeu HTTP ${response.code}" }
        checkNotNull(response.body).bytes()
    }

private fun modId(file: File): String? = runCatching {
    ZipFile(file).use { zip ->
        zip.getEntry("fabric.mod.json")?.let { entry ->
            zip.getInputStream(entry).reader().use {
                JsonParser.parseReader(it).asJsonObject.get("id").asString
            }
        }
    }
}.getOrNull()

private fun installedModIds(mods: File): Set<String> =
    mods.listFiles().orEmpty().filter { it.isFile }.mapNotNull(::modId).toSet()

/** Baixa tudo antes de copiar, para não deixar um mod sem a dependência. */
fun installPerformanceMods(gameDir: File, minecraft: String): BlocoModsReport {
    val mods = File(gameDir, "mods")
    check(mods.isDirectory || mods.mkdirs()) { "Não foi possível criar a pasta mods" }
    val staging = File(gameDir, ".bloco-mods-tmp")
    staging.deleteRecursively()
    check(staging.mkdirs()) { "Não foi possível criar a pasta temporária" }

    val existing = installedModIds(mods)
    val installed = mutableListOf<String>()
    val present = mutableListOf<String>()
    val skipped = mutableListOf<String>()
    val visited = mutableSetOf<String>()

    fun fetch(project: String, required: Boolean) {
        val url = "$API/project/$project/version".toHttpUrl().newBuilder()
            .addQueryParameter("loaders", "[\"fabric\"]")
            .addQueryParameter("game_versions", "[\"$minecraft\"]")
            .build().toString()
        val version = pickModVersion(get(url).decodeToString())
        if (version == null) {
            check(!required) { "Dependência $project sem versão para $minecraft" }
            skipped += "$project (sem versão para $minecraft)"
            return
        }
        if (!visited.add(version.get("project_id").asString)) return

        version.getAsJsonArray("dependencies").map { it.asJsonObject }
            .filter { it.get("dependency_type").asString == "required" }
            .forEach { dependency ->
                dependency.get("project_id")?.takeIf { !it.isJsonNull }
                    ?.let { fetch(it.asString, true) }
            }

        val files = version.getAsJsonArray("files").map { it.asJsonObject }
        val file = files.firstOrNull { it.get("primary").asBoolean } ?: files.first()
        val name = File(file.get("filename").asString).name
        val bytes = get(file.get("url").asString)
        val sha1 = MessageDigest.getInstance("SHA-1").digest(bytes)
            .joinToString("") { "%02x".format(it) }
        check(sha1 == file.getAsJsonObject("hashes").get("sha1").asString) {
            "Arquivo corrompido: $name"
        }
        val temp = File(staging, name)
        temp.writeBytes(bytes)
        val id = modId(temp)
        if ((id != null && id in existing) || File(mods, name).exists() ||
            File(mods, "$name.disabled").exists()
        ) {
            temp.delete()
            present += project
        } else {
            installed += name
        }
    }

    try {
        performanceMods.forEach { (slug, id) ->
            when {
                id in existing -> present += slug
                slug == "sodium" && sodiumBlocked(minecraft) ->
                    skipped += "sodium (falha em Mali nas versões 26.x)"
                slug == "sodium" && "optifabric" in existing ->
                    skipped += "sodium (conflita com OptiFabric)"
                else -> fetch(slug, false)
            }
        }
        staging.listFiles().orEmpty().forEach { temp ->
            temp.copyTo(File(mods, temp.name), overwrite = false)
        }
    } finally {
        staging.deleteRecursively()
    }
    return BlocoModsReport(installed, present, skipped)
}
