package dev.blnt.beans.sidecar.model;

import com.fasterxml.jackson.annotation.JsonSubTypes;
import com.fasterxml.jackson.annotation.JsonTypeInfo;
import java.util.List;

/** Matches Rust's internally tagged location object. */
@JsonTypeInfo(use = JsonTypeInfo.Id.NAME, include = JsonTypeInfo.As.PROPERTY, property = "type")
@JsonSubTypes({
    @JsonSubTypes.Type(value = Location.Filesystem.class, name = "filesystem"),
    @JsonSubTypes.Type(value = Location.Virtual.class, name = "virtual")
})
public sealed interface Location {
    static Location file(String path) {
        return new Filesystem(path, List.of());
    }

    record Filesystem(String root, List<String> members) implements Location {}

    record Virtual(String uri) implements Location {}
}
