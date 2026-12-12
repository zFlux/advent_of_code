class CommaSeperatedRangesParser
    class << self
        def parse(file_name)
            file_path = File.join(Dir.pwd, file_name)
            ranges = []
            File.open(file_path, "r") do |file|
                file.each_line do |line|
                    comma_seperated_ranges = line.split(",")
                    comma_seperated_ranges.each do |range|
                        ranges << range.split("-").map(&:strip)
                    end
                end
            end
            ranges
        end
    end
end