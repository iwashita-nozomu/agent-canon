get_filename_component(_experiment_dir "${CMAKE_CURRENT_LIST_DIR}" DIRECTORY)
get_filename_component(_experiment_name "${_experiment_dir}" NAME)
add_executable("${_experiment_name}" "${_experiment_dir}/topic.cpp")
