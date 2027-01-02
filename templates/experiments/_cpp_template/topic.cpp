#include <iostream>
#include <string>

namespace experiment {

struct Request {
  std::string config_path;
  std::string case_id;
};

struct Result {
  std::string raw_output;
};

// The experiment defines its inputs and computation here.
Result run(const Request &request);

} // namespace experiment

int main(int argc, char *argv[]) {
  experiment::Request request;
  for (int i = 1; i < argc; i += 2) {
    const std::string option = argv[i];
    if (i + 1 == argc || argv[i + 1][0] == '\0') {
      std::cerr << option << " requires a value\n";
      return 2;
    }
    if (option == "--config" && request.config_path.empty()) {
      request.config_path = argv[i + 1];
    } else if (option == "--case-id" && request.case_id.empty()) {
      request.case_id = argv[i + 1];
    } else {
      std::cerr << "usage: " << argv[0] << " [--config PATH] [--case-id ID]\n";
      return 2;
    }
  }

  const experiment::Result result = experiment::run(request);
  std::cout << result.raw_output;
  return std::cout ? 0 : 1;
}
