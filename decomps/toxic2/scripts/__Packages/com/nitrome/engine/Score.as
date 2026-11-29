class com.nitrome.engine.Score
{
   static var _value;
   static var r;
   static var reset;
   static var STEPS = 0;
   function Score()
   {
   }
   static function init()
   {
      rotate();
      _value = r;
   }
   static function set value(v)
   {
      if(--reset <= 0)
      {
         rotate();
      }
      _value = r + v;
   }
   static function get value()
   {
      return _value - r;
   }
   static function rotate()
   {
      reset = (Math.random() * STEPS >> 0) + 1;
      r = 100000 + (Math.random() * 200000 >> 0);
   }
}
