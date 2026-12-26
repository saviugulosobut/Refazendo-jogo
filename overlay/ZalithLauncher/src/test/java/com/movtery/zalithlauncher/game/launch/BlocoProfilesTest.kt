package com.movtery.zalithlauncher.game.launch

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import java.nio.file.Files

class BlocoProfilesTest {
    @Test
    fun eachProfileWritesItsDistanceAndKeepsOneLinePerKey() {
        val dir = Files.createTempDirectory("bloco-profiles").toFile()
        try {
            mapOf(BlocoProfile.BATATA to 2, BlocoProfile.EQUILIBRADO to 4, BlocoProfile.BONITO to 6)
                .forEach { (profile, distance) ->
                    applyBlocoLightProfile(dir, 3955, profile.options)
                    val lines = dir.resolve("options.txt").readLines()
                    assertTrue("renderDistance:$distance" in lines)
                    assertEquals(1, lines.count { it.startsWith("renderDistance:") })
                }
        } finally {
            dir.deleteRecursively()
        }
    }

    @Test
    fun heapFollowsDeviceRamAndCustomArgsAreKept() {
        assertEquals(1280, blocoHeapMb(3700, BlocoProfile.EQUILIBRADO))
        assertEquals(2048, blocoHeapMb(7600, BlocoProfile.EQUILIBRADO))
        assertEquals("-Xss2M", blocoJvmArgs("-Xss2M", ""))
        assertEquals("", blocoJvmArgs("", "-Xss2M"))
        assertEquals(BLOCO_JVM_ARGS, blocoJvmArgs("", ""))
    }
}
