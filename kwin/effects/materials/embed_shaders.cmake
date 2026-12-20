# Generates lumenshaders.h with embedded shader source literals so live-reloaded
# plugin copies never collide in Qt's global QResource table.
string(REPLACE "," ";" SHADER_LIST "${SHADER_NAMES}")
set(out "#pragma once\n\n#include <QByteArray>\n#include <string_view>\n\nnamespace KWin::LumenShaders\n{\ninline QByteArray source(std::string_view name)\n{\n")
foreach(fname IN LISTS SHADER_LIST)
    file(READ "${SHADER_DIR}/${fname}" content)
    string(FIND "${content}" ")LUMEN_SHADER\"" delim_pos)
    if(NOT delim_pos EQUAL -1)
        message(FATAL_ERROR "Shader ${fname} contains raw string delimiter )LUMEN_SHADER\"")
    endif()
    string(APPEND out "    if (name == \"${fname}\") {\n        return QByteArrayLiteral(R\"LUMEN_SHADER(${content})LUMEN_SHADER\");\n    }\n")
endforeach()
string(APPEND out "    return {};\n}\n} // namespace KWin::LumenShaders\n")
file(WRITE "${OUTPUT_FILE}" "${out}")
