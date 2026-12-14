package com.mojang.authlib.minecraft;
import java.util.Map;
public class MinecraftProfileTexture {
    public enum Type { SKIN, CAPE, ELYTRA }
    public final String url;
    public MinecraftProfileTexture(String url, Map<String, String> metadata) { this.url = url; }
}
