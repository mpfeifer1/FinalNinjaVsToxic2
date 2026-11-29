package com.nitrome.engine
{
   import flash.display.Sprite;
   
   public class Debris extends Sprite
   {
      
      public var _y:Number;
      
      public var dir:Number;
      
      public var active:Boolean;
      
      public var px:Number;
      
      public var py:Number;
      
      public var temp_x:Number;
      
      public var temp_y:Number;
      
      public var spinning:Boolean;
      
      public var _x:Number;
      
      public function Debris()
      {
         super();
         this.dir = Math.random() > 0.5 ? 15 : -15;
         this.spinning = true;
         this.active = true;
      }
      
      public function main() : *
      {
         this.verlet();
         this.updateMC();
      }
      
      protected function verlet() : void
      {
         var _loc1_:* = this._x;
         var _loc2_:* = this._y;
         this._x += (this._x - this.px) * 0.95;
         this._y += this._y - this.py + 1;
         this.px = _loc1_;
         this.py = _loc2_;
      }
      
      public function addVelocity(param1:Number, param2:Number) : void
      {
         this.px -= param1;
         this.py -= param2;
      }
      
      protected function updateMC() : void
      {
         if(this.spinning)
         {
            rotation += this.dir;
         }
         x = this._x >> 0;
         y = this._y >> 0;
      }
   }
}

