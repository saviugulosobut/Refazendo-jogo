package com.movtery.zalithlauncher.ui.screens.content.versions

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import com.movtery.zalithlauncher.game.addons.modloader.ModLoader
import com.movtery.zalithlauncher.game.download.installPerformanceMods
import com.movtery.zalithlauncher.game.launch.BlocoProfile
import com.movtery.zalithlauncher.game.launch.applyBlocoLightProfile
import com.movtery.zalithlauncher.game.launch.blocoHeapMb
import com.movtery.zalithlauncher.game.launch.blocoJvmArgs
import com.movtery.zalithlauncher.game.launch.clientDataVersion
import com.movtery.zalithlauncher.game.renderer.renderers.MobileGluesRenderer
import com.movtery.zalithlauncher.game.version.installed.GraphicsApi
import com.movtery.zalithlauncher.game.version.installed.Version
import com.movtery.zalithlauncher.game.version.installed.VersionInfoParser
import com.movtery.zalithlauncher.setting.GameSettings
import com.movtery.zalithlauncher.setting.RendererSettings
import com.movtery.zalithlauncher.setting.enums.ResolutionRule
import com.movtery.zalithlauncher.ui.components.SimpleAlertDialog
import com.movtery.zalithlauncher.ui.screens.content.versions.elements.StatefulVersionConfig
import com.movtery.zalithlauncher.utils.platform.bytesToMB
import com.movtery.zalithlauncher.utils.platform.getMaxMemoryForSettings
import com.movtery.zalithlauncher.utils.platform.getTotalMemory
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

@Composable
internal fun BlocoPerformancePanel(
    modifier: Modifier,
    enabled: Boolean,
    version: Version,
    stateful: StatefulVersionConfig
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var busy by remember { mutableStateOf(false) }
    var message by remember { mutableStateOf<String?>(null) }
    val ram = remember { getTotalMemory(context).bytesToMB().toLong() }
    val info = version.getVersionInfo()
    val fabric = info?.hasLoader(ModLoader.FABRIC) == true

    fun runTask(block: suspend () -> String) {
        busy = true
        scope.launch {
            try {
                message = block()
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                message = "Falhou: " + (e.message ?: e.toString())
            } finally {
                busy = false
            }
        }
    }

    Column(modifier = modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Text("Desempenho (Moto G14) · RAM detectada: $ram MB", style = MaterialTheme.typography.titleSmall)
        BlocoProfile.entries.forEach { profile ->
            Button(
                modifier = Modifier.fillMaxWidth(),
                enabled = enabled && !busy,
                onClick = {
                    runTask {
                        withContext(Dispatchers.IO) {
                            val inherits = runCatching { VersionInfoParser(version).build().inheritsFrom }.getOrNull()
                            val jar = version.getInheritedClientJar(inherits) ?: version.getClientJar()
                            val data = clientDataVersion(jar) ?: 5136.takeIf { info?.minecraftVersion == "26.4" }
                            applyBlocoLightProfile(version.getGameDir(), data, profile.options)
                        }
                        val heap = minOf(blocoHeapMb(ram, profile), getMaxMemoryForSettings(context))
                        stateful.ramAllocation = heap
                        stateful.jvmArgs = blocoJvmArgs(stateful.jvmArgs, GameSettings.jvmArgs.getValue())
                        stateful.renderer = MobileGluesRenderer.getUniqueIdentifier()
                        if (info?.minecraftVersion == "26.4") stateful.graphicsApi = GraphicsApi.OPENGL
                        RendererSettings.resolutionRatio.save(profile.resolution)
                        RendererSettings.resolutionRule.save(ResolutionRule.PERCENTAGE)
                        "Perfil ${profile.label}: resolução ${profile.resolution}%, $heap MB, MobileGlues."
                    }
                }
            ) { Text("Perfil ${profile.label}") }
        }
        Button(
            modifier = Modifier.fillMaxWidth(),
            enabled = enabled && !busy && fabric,
            onClick = {
                runTask {
                    check(version.isIsolation()) { "Ative o isolamento de versão antes de instalar os mods." }
                    val minecraft = checkNotNull(info?.minecraftVersion)
                    withContext(Dispatchers.IO) {
                        installPerformanceMods(version.getGameDir(), minecraft).text()
                    }
                }
            }
        ) {
            Text(
                when {
                    busy -> "Aguarde…"
                    fabric -> "Instalar mods de desempenho"
                    else -> "Mods de desempenho: requer Fabric"
                }
            )
        }
    }

    message?.let { text ->
        SimpleAlertDialog(
            title = "Bloco Leve",
            text = text,
            onDismiss = { message = null },
            onConfirm = { message = null }
        )
    }
}
