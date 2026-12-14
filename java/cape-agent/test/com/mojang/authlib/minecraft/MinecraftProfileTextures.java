package com.mojang.authlib.minecraft;
import com.mojang.authlib.SignatureState;
public class MinecraftProfileTextures {
    private final MinecraftProfileTexture skin, cape, elytra;
    private final SignatureState state;
    public MinecraftProfileTextures(MinecraftProfileTexture s, MinecraftProfileTexture c, MinecraftProfileTexture e, SignatureState x) { skin = s; cape = c; elytra = e; state = x; }
    public MinecraftProfileTexture skin() { return skin; }
    public MinecraftProfileTexture cape() { return cape; }
    public MinecraftProfileTexture elytra() { return elytra; }
    public SignatureState signatureState() { return state; }
}
