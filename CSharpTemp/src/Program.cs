static class Program {
    private static void Main() {
        int[] array = [.. Enumerable.Range(1, 100)];
        Console.WriteLine($"Teacher answer: {Teacher(array)}, Gauss answer: {Gauss(array)}");
    }

    private static int Teacher(int[] nums) {
        int res = 0;
        foreach (int num in nums) {
            res += num;
        }
        return res;
    }

    private static int Gauss(int[] nums) {
        int first = nums[0];
        int last = nums[^1];  // 取最后一个元素
        return (first + last) * nums.Length / 2;
    }
}
