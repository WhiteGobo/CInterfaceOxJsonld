include(FetchContent)

FetchContent_Declare(
	Corrosion
	GIT_REPOSITORY https://github.com/corrosion-rs/corrosion.git
	GIT_TAG v0.6 # Optionally specify a commit hash, version tag or branch here
	FIND_PACKAGE_ARGS
)
FetchContent_MakeAvailable(Corrosion)

FetchContent_Declare(
	CIriHelper
	GIT_REPOSITORY https://github.com/WhiteGobo/CIriHelper.git
	FIND_PACKAGE_ARGS
)
FetchContent_MakeAvailable(CIriHelper)
