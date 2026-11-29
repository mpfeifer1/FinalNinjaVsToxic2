package com.nitrome.engine_specific
{
   import com.nitrome.engine.Rect;
   
   public class Block extends Rect
   {
      
      public var active:Boolean;
      
      public var stacked:int;
      
      public var force_field:Boolean = false;
      
      public var block:Boolean = true;
      
      public var moving_block:Boolean = false;
      
      public var attachable:Boolean;
      
      public function Block(param1:Number, param2:Number, param3:Number, param4:Number)
      {
         super(param1,param2,param3,param4);
         this.stacked = 0;
         this.attachable = true;
         this.active = true;
      }
      
      public function stack(param1:int) : void
      {
         this.stacked |= param1;
      }
   }
}

