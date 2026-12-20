find_package(KWin REQUIRED)
find_package(KDecoration3 REQUIRED)
find_package(KF6 ${KF_MIN_VERSION} REQUIRED COMPONENTS Config)
find_package(XCB REQUIRED COMPONENTS XCB)

set(LUMEN_SHADER_NAMES
    downsample.frag
    onscreen.frag
    onscreen_rounded.frag
    onscreen_rounded.vert
    popup.frag
    popup.vert
    upsample.frag
    vertex.vert
)
set(LUMEN_SHADER_FILES)
foreach(_shader IN LISTS LUMEN_SHADER_NAMES)
    list(APPEND LUMEN_SHADER_FILES ${CMAKE_CURRENT_SOURCE_DIR}/shaders/${_shader})
endforeach()
string(JOIN "," LUMEN_SHADER_NAMES_CSV ${LUMEN_SHADER_NAMES})

set(LUMEN_SHADERS_HEADER ${CMAKE_CURRENT_BINARY_DIR}/lumenshaders.h)
add_custom_command(
    OUTPUT ${LUMEN_SHADERS_HEADER}
    COMMAND ${CMAKE_COMMAND}
        -DSHADER_DIR=${CMAKE_CURRENT_SOURCE_DIR}/shaders
        -DSHADER_NAMES=${LUMEN_SHADER_NAMES_CSV}
        -DOUTPUT_FILE=${LUMEN_SHADERS_HEADER}
        -P ${CMAKE_CURRENT_SOURCE_DIR}/embed_shaders.cmake
    DEPENDS ${LUMEN_SHADER_FILES} ${CMAKE_CURRENT_SOURCE_DIR}/embed_shaders.cmake
    COMMENT "Embedding lumen_materials shaders"
)

add_library(lumen_materials MODULE lumenmaterials.cpp ${LUMEN_SHADERS_HEADER})
target_include_directories(lumen_materials PRIVATE ${LUMEN_GEN_DIR} ${CMAKE_CURRENT_BINARY_DIR})
target_link_libraries(lumen_materials PRIVATE KWin::kwin KDecoration3::KDecoration KF6::ConfigCore Qt6::Gui XCB::XCB)
install(TARGETS lumen_materials DESTINATION ${KDE_INSTALL_PLUGINDIR}/kwin/effects/plugins)
set_property(TARGET lumen_materials APPEND PROPERTY AUTOMOC_MACRO_NAMES KWIN_EFFECT_FACTORY_SUPPORTED_ENABLED)
