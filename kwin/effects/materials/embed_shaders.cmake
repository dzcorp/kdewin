# Generates lumenshaders.h with embedded shader source literals so live-reloaded
# plugin copies never collide in Qt's global QResource table.
set(SHADER_NAMES
    downsample.frag
    noise.frag
    onscreen.frag
    onscreen_rounded.frag
    onscreen_rounded.vert
    popup.frag
    popup.vert
    upsample.frag
    vertex.vert
)

set(out "#pragma once\n\n#include <QByteArray>\n#include <string_view>\n\nnamespace KWin::LumenShaders\n{\ninline QByteArray source(std::string_view name)\n{\n")
foreach(fname IN LISTS SHADER_NAMES)
    file(READ "${SHADER_DIR}/${fname}" content)
    string(APPEND out "    if (name == \"${fname}\") {\n        return QByteArrayLiteral(R\"LUMEN_SHADER(${content})LUMEN_SHADER\");\n    }\n")
endforeach()
string(APPEND out "    return {};\n}\n} // namespace KWin::LumenShaders\n")
file(WRITE "${OUTPUT_FILE}" "${out}")
