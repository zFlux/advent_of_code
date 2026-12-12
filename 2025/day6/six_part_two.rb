require_relative '../lib/challenge'
require_relative '../lib/vertical_column_math_parser'
require 'debug'

class SixPartTwo < Challenge
    def initialize
        super(parser: VerticalColumnMathParser, 
              solver: self, 
              inputs: ["inputs/sample_input.txt", "inputs/input.txt"])
    end
    
    def solve(problems)
        results = []
        problems.each do |problem|
            results << evaluate_problem(problem)
        end
        results.sum
    end

    def evaluate_problem(problem)
        # remove the last element from the problem as the operator
        operator = problem.pop
        result = 0
        result = problem.sum if operator == "+"
        result = problem.reduce(:*) if operator == "*"
        result
    end

end

if __FILE__ == $0
   SixPartTwo.new.run
end