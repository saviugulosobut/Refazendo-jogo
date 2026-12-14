package com.mojang.authlib;
import java.util.UUID;
import com.mojang.authlib.properties.Property;
public class GameProfile {
    private final UUID id; public final Property property;
    public GameProfile(UUID id, Property property) { this.id = id; this.property = property; }
    public UUID id() { return id; }
    public UUID getId() { return id; }
}
