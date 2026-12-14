package com.mojang.authlib.yggdrasil;
import java.util.Map;
import java.util.HashMap;
import com.mojang.authlib.GameProfile;
import com.mojang.authlib.SignatureState;
import com.mojang.authlib.minecraft.MinecraftProfileTexture;
import com.mojang.authlib.minecraft.MinecraftProfileTextures;
import com.mojang.authlib.properties.Property;
public class YggdrasilMinecraftSessionService {
    public Map<MinecraftProfileTexture.Type, MinecraftProfileTexture> getTextures(GameProfile profile, boolean secure) { Map<MinecraftProfileTexture.Type, MinecraftProfileTexture> result = new HashMap<MinecraftProfileTexture.Type, MinecraftProfileTexture>(); result.put(MinecraftProfileTexture.Type.SKIN, new MinecraftProfileTexture("skin", null)); return result; }
    public String joinServer(String token) { return token; }
    public Property getPackedTextures(GameProfile profile) { return profile.property; }
    public MinecraftProfileTextures unpackTextures(Property property) { return new MinecraftProfileTextures(new MinecraftProfileTexture("skin", null), null, null, "invalid".equals(property.value) ? SignatureState.INVALID : SignatureState.SIGNED); }
}
