package com.nitrome.engine_specific
{
   import com.nitrome.engine.Dot;
   import com.nitrome.engine.Spring;
   
   public class Rope extends Spring
   {
      
      public static const UP_LEFT:int = 1;
      
      public static const UP_RIGHT:int = 2;
      
      public static const DOWN_LEFT:int = 4;
      
      public static const DOWN_RIGHT:int = 8;
      
      public var from:int = 0;
      
      public var unwrap_y:Number;
      
      public var unwrap_x:Number;
      
      public var block:Block;
      
      public function Rope(param1:Dot, param2:Dot)
      {
         super(param1,param2);
      }
   }
}

