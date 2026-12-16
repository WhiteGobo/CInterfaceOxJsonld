include(cwalk.cmake)

include(CTest)
include(helper_functions.cmake)

add_executable(minimalserialize minimalserialize.c)
target_link_libraries(minimalserialize PUBLIC
	CInterfaceOxJsonld
	BasicRDFGraphComparator
)
add_test(NAME "minimal_serialize_test" COMMAND minimalserialize)

add_executable(testdriver_toRdfTest
	testdriverA.c
	#helper_lib_graph.c
	#helper_lib_graph.h
)

target_link_libraries(testdriver_toRdfTest PUBLIC
	CInterfaceOxJsonld
)

target_link_libraries(testdriver_toRdfTest PRIVATE
	NQuadsRDF
	BasicRDFGraphComparator
	cwalk
)

target_include_directories(testdriver_toRdfTest PUBLIC "${CMAKE_CURRENT_SOURCE_DIR}")

include(toRdftests.cmake)
