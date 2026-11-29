package com.nitrome.engine_specific
{
   public class RayCastReport
   {
      
      public var found:Boolean;
      
      public var block:Block;
      
      public var access_side:int;
      
      public var ex:Number;
      
      public var ey:Number;
      
      public var map_x:int;
      
      public var map_y:int;
      
      public var ax:Number;
      
      public var ay:Number;
      
      public var exit_side:int;
      
      public function RayCastReport(param1:* = null, param2:* = 0, param3:* = 0, param4:* = 0, param5:* = 0, param6:* = 0, param7:* = false)
      {
         super();
         this.block = param1;
         this.map_x = param2;
         this.map_y = param3;
         this.ax = param4;
         this.ay = param5;
         this.access_side = param6;
         this.found = param7;
      }
   }
}

