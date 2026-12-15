
add_library(CInterfaceOxJsonld_CHelperlib STATIC CInterfaceOxJsonld_CHelperlib.c)
corrosion_import_crate(MANIFEST_PATH jsonld/Cargo.toml)
corrosion_link_libraries(CInterfaceOxJsonld
	CInterfaceOxJsonld_CHelperlib
	CIriHelper
)
target_sources(CInterfaceOxJsonld INTERFACE
        FILE_SET HEADERS
        BASE_DIRS include
	FILES
	include/CInterfaceOxJsonld.h
)
if(CINTERFACEOXJSONLD_HTTP_SUPPORT)
	target_link_libraries(CInterfaceOxJsonld INTERFACE OpenSSL::SSL)
	corrosion_set_features(CInterfaceOxJsonld
		ALL_FEATURES ON
		#FEATURES
	)
else()
	corrosion_set_features(CInterfaceOxJsonld
		ALL_FEATURES OFF
		#FEATURES
	)
endif()
corrosion_install(TARGETS CInterfaceOxJsonld EXPORT CInterfaceOxJsonldtargets)


## Installation thingies

#include(create-readme.cmake)

include(CMakePackageConfigHelpers)
set(ConfigPackageLocation lib/cmake/CInterfaceOxJsonld)
set(ConfigVersionCMake
	"${CMAKE_CURRENT_BINARY_DIR}/CInterfaceOxJsonld/CInterfaceOxJsonldConfigVersion.cmake"
)
write_basic_package_version_file(
	"${ConfigVersionCMake}"
	VERSION ${CInterfaceOxJsonld_VERSION}
	COMPATIBILITY AnyNewerVersion
)
install(EXPORT CInterfaceOxJsonldtargets
	FILE CInterfaceOxJsonldTargets.cmake
	NAMESPACE
		CInterfaceOxJsonld::
	DESTINATION
		${ConfigPackageLocation}
)
install(FILES
	#cmake/ClimbingStatsConfig.cmake
	"${ConfigVersionCMake}"
	DESTINATION ${ConfigPackageLocation}
	COMPONENT Release
)
