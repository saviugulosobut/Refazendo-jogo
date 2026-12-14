import java.util.UUID;
import java.util.Map;
import com.mojang.authlib.GameProfile;
import com.mojang.authlib.SignatureState;
import com.mojang.authlib.minecraft.MinecraftProfileTexture;
import com.mojang.authlib.minecraft.MinecraftProfileTextures;
import com.mojang.authlib.properties.Property;
import com.mojang.authlib.yggdrasil.YggdrasilMinecraftSessionService;
import com.mojang.authlib.services.MinecraftServicesSessionService;

public class CapeAgentTest {
    private static void check(boolean condition) { if (!condition) throw new AssertionError(); }
    public static void main(String[] args) {
        UUID player = UUID.fromString("12345678-1234-1234-1234-123456789abc");
        GameProfile own = new GameProfile(player, new Property("textures", "signed"));
        GameProfile other = new GameProfile(UUID.randomUUID(), new Property("textures", "other"));
        YggdrasilMinecraftSessionService old = new YggdrasilMinecraftSessionService();
        Map<MinecraftProfileTexture.Type, MinecraftProfileTexture> ours = old.getTextures(own, true);
        check(ours.get(MinecraftProfileTexture.Type.CAPE).url.equals(System.getProperty("bloco.cape.url")));
        check(ours.get(MinecraftProfileTexture.Type.SKIN).url.equals("skin"));
        check(!old.getTextures(other, true).containsKey(MinecraftProfileTexture.Type.CAPE));
        check(old.joinServer("unchanged").equals("unchanged"));
        check(old.unpackTextures(old.getPackedTextures(own)).signatureState() == SignatureState.UNSIGNED);
        check(old.unpackTextures(old.getPackedTextures(own)).skin().url.equals("skin"));
        check(old.unpackTextures(old.getPackedTextures(other)).cape() == null);
        GameProfile withoutSkin = new GameProfile(player, null);
        Property sentinel = old.getPackedTextures(withoutSkin);
        check(sentinel != null && old.unpackTextures(sentinel).cape() != null);
        GameProfile invalid = new GameProfile(player, new Property("textures", "invalid"));
        MinecraftProfileTextures rejected = old.unpackTextures(old.getPackedTextures(invalid));
        check(rejected.signatureState() == SignatureState.INVALID && rejected.cape() == null);
        MinecraftServicesSessionService latest = new MinecraftServicesSessionService();
        check(latest.unpackTextures(latest.getPackedTextures(own)).cape() != null);
        check(latest.unpackTextures(latest.getPackedTextures(other)).cape() == null);
        System.out.println("Cape agent tests passed");
    }
}
