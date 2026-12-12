class Challenge
    
    def initialize(parser:, solver:, inputs:)
        # infer the day number and part number from the class name
        class_name = self.class.name
        @day = class_name.split("Part")[0]
        @part = class_name.split("Part")[1]
        @parser = parser
        @solver = solver
        @inputs = inputs
    end

    def run
        puts "--------------------------------"
        puts "Day #{@day}, Part #{@part}"
        @inputs.each do |input|
            time_start = Time.now
            result = @solver.solve(@parser.parse(input))
            time_end = Time.now
            time_taken = time_end - time_start
            # round the time to 3 decimal places
            time_taken = time_taken.round(3)

            puts "Result: #{result}"
            puts "Time: #{time_taken} seconds"
            puts "Input: #{input}\n\n"
        end
    end
end