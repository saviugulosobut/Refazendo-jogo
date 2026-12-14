package bloco.cape;

import java.lang.instrument.ClassFileTransformer;
import java.lang.instrument.Instrumentation;
import java.security.ProtectionDomain;
import java.util.Collections;
import java.util.IdentityHashMap;
import java.util.Map;
import moe.yushi.authlibinjector.internal.org.objectweb.asm.ClassReader;
import moe.yushi.authlibinjector.internal.org.objectweb.asm.ClassVisitor;
import moe.yushi.authlibinjector.internal.org.objectweb.asm.ClassWriter;
import moe.yushi.authlibinjector.internal.org.objectweb.asm.MethodVisitor;
import moe.yushi.authlibinjector.internal.org.objectweb.asm.Opcodes;

/** Local cosmetic override. It does not change network authentication or signed properties. */
public final class CapeAgent {
    private static final Map<Object, Boolean> OWN_PROPERTIES = Collections.synchronizedMap(new IdentityHashMap<Object, Boolean>());
    private static String playerId;
    private static String capeUrl;

    public static void premain(String ignored, Instrumentation instrumentation) {
        try {
            playerId = System.getProperty("bloco.cape.player", "").replace("-", "").toLowerCase(java.util.Locale.ROOT);
            if (!playerId.matches("[0-9a-f]{32}")) return;
            capeUrl = System.getProperty("bloco.cape.url");
            if (capeUrl == null || !capeUrl.matches("http://127\\.0\\.0\\.1:[0-9]+/textures/[0-9a-f]{64}")) return;
            instrumentation.addTransformer(new Transformer());
        } catch (Throwable e) {
            System.err.println("Bloco Leve: cape override unavailable: " + e);
        }
    }

    private static boolean isPlayer(Object profile) throws Exception {
        Object id;
        try { id = profile.getClass().getMethod("id").invoke(profile); }
        catch (NoSuchMethodException e) { id = profile.getClass().getMethod("getId").invoke(profile); }
        return id != null && playerId.equals(id.toString().replace("-", "").toLowerCase(java.util.Locale.ROOT));
    }

    /** The result and signature of Mojang's normal texture check are preserved. */
    public static Object legacy(Object result, Object profile) {
        try {
            if (!isPlayer(profile) || !(result instanceof Map)) return result;
            ClassLoader loader = profile.getClass().getClassLoader();
            Class<?> type = loader.loadClass("com.mojang.authlib.minecraft.MinecraftProfileTexture$Type");
            Class<?> texture = loader.loadClass("com.mojang.authlib.minecraft.MinecraftProfileTexture");
            Object cape = type.getField("CAPE").get(null);
            Object image = texture.getConstructor(String.class, Map.class).newInstance(capeUrl, null);
            @SuppressWarnings("unchecked") Map<Object, Object> original = (Map<Object, Object>) result;
            Map<Object, Object> copy = new java.util.HashMap<Object, Object>(original);
            copy.put(cape, image);
            return copy;
        } catch (Throwable e) {
            System.err.println("Bloco Leve: could not apply cape: " + e);
            return result;
        }
    }

    /** Mark the local player's property, including profiles without a custom skin. */
    public static Object packed(Object result, Object profile) {
        try {
            if (!isPlayer(profile)) return result;
            if (result == null) {
                Class<?> property = profile.getClass().getClassLoader().loadClass("com.mojang.authlib.properties.Property");
                result = property.getConstructor(String.class, String.class).newInstance("textures", "e30=");
            }
            OWN_PROPERTIES.put(result, Boolean.TRUE);
            return result;
        } catch (Throwable e) {
            System.err.println("Bloco Leve: could not mark local profile: " + e);
            return result;
        }
    }

    public static Object unpacked(Object result, Object property) {
        try {
            if (property == null || !OWN_PROPERTIES.containsKey(property) || result == null) return result;
            Class<?> resultType = result.getClass();
            Object signature = resultType.getMethod("signatureState").invoke(result);
            if ("INVALID".equals(signature.toString())) return result;
            ClassLoader loader = resultType.getClassLoader();
            Class<?> imageType = loader.loadClass("com.mojang.authlib.minecraft.MinecraftProfileTexture");
            Class<?> signatureType = loader.loadClass("com.mojang.authlib.SignatureState");
            Object cape = imageType.getConstructor(String.class, Map.class).newInstance(capeUrl, null);
            Object skin = resultType.getMethod("skin").invoke(result);
            Object elytra = resultType.getMethod("elytra").invoke(result);
            // The modified appearance must not be presented as Mojang-signed.
            Object unsigned = signatureType.getField("UNSIGNED").get(null);
            return resultType.getConstructor(imageType, imageType, imageType, signatureType)
                .newInstance(skin, cape, elytra, unsigned);
        } catch (Throwable e) {
            System.err.println("Bloco Leve: could not apply cape: " + e);
            return result;
        }
    }

    private static final class Transformer implements ClassFileTransformer {
        @Override public byte[] transform(ClassLoader loader, String name, Class<?> redefining,
                ProtectionDomain domain, byte[] bytes) {
            if (!"com/mojang/authlib/yggdrasil/YggdrasilMinecraftSessionService".equals(name)
                    && !"com/mojang/authlib/services/MinecraftServicesSessionService".equals(name)) return null;
            try {
                ClassReader reader = new ClassReader(bytes);
                ClassWriter writer = new ClassWriter(reader, ClassWriter.COMPUTE_MAXS);
                final boolean[] changed = { false };
                reader.accept(new ClassVisitor(Opcodes.ASM9, writer) {
                    @Override public MethodVisitor visitMethod(int access, String method, String descriptor,
                            String signature, String[] exceptions) {
                        MethodVisitor delegate = super.visitMethod(access, method, descriptor, signature, exceptions);
                        String callback = null, output = null;
                        if ("getTextures".equals(method) && descriptor.equals("(Lcom/mojang/authlib/GameProfile;Z)Ljava/util/Map;")) {
                            callback = "legacy"; output = "java/util/Map";
                        } else if ("getPackedTextures".equals(method) && descriptor.equals("(Lcom/mojang/authlib/GameProfile;)Lcom/mojang/authlib/properties/Property;")) {
                            callback = "packed"; output = "com/mojang/authlib/properties/Property";
                        } else if ("unpackTextures".equals(method) && descriptor.equals("(Lcom/mojang/authlib/properties/Property;)Lcom/mojang/authlib/minecraft/MinecraftProfileTextures;")) {
                            callback = "unpacked"; output = "com/mojang/authlib/minecraft/MinecraftProfileTextures";
                        }
                        if (callback == null) return delegate;
                        changed[0] = true;
                        final String call = callback, target = output;
                        return new MethodVisitor(Opcodes.ASM9, delegate) {
                            @Override public void visitInsn(int opcode) {
                                if (opcode == Opcodes.ARETURN) {
                                    super.visitVarInsn(Opcodes.ALOAD, 1);
                                    super.visitMethodInsn(Opcodes.INVOKESTATIC, "bloco/cape/CapeAgent", call,
                                            "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", false);
                                    super.visitTypeInsn(Opcodes.CHECKCAST, target);
                                }
                                super.visitInsn(opcode);
                            }
                        };
                    }
                }, 0);
                return changed[0] ? writer.toByteArray() : null;
            } catch (Throwable e) {
                System.err.println("Bloco Leve: could not instrument authlib: " + e);
                return null;
            }
        }
    }
}
