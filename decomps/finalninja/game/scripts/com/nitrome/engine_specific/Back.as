package com.nitrome.engine_specific
{
   import com.nitrome.engine.Dot;
   import flash.display.MovieClip;
   import flash.display.Sprite;
   import flash.events.Event;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol338")]
   public class Back extends Sprite
   {
      
      public static const TRAIL_COL:int = 16751440;
      
      public static const NUM_TRAILS:int = 8;
      
      private var i:int;
      
      private var j:int;
      
      private var speeds:Array;
      
      private var dot:Dot;
      
      public var buildings_1:MovieClip;
      
      public var buildings_2:MovieClip;
      
      private var car_holder:Sprite;
      
      private var cars:Array;
      
      public function Back()
      {
         var _loc1_:Sprite = null;
         super();
         this.cars = new Array();
         this.speeds = new Array();
         this.car_holder = new Sprite();
         this.i = 0;
         while(this.i < NUM_TRAILS)
         {
            _loc1_ = Math.random() >= 0.5 ? new CarMC1() : new CarMC2();
            _loc1_.x = Math.random() * 550;
            _loc1_.y = 150 + Math.random() * 200;
            this.speeds.push((2 + (Math.random() * 2 >> 0)) * (Math.random() >= 0.5 ? 1 : -1));
            this.car_holder.addChild(_loc1_);
            this.cars.push(_loc1_);
            ++this.i;
         }
         addChildAt(this.car_holder,1);
         addEventListener(Event.ENTER_FRAME,this.onEnterFrame,false,0,true);
      }
      
      public function onEnterFrame(param1:Event) : void
      {
         this.i = 0;
         while(this.i < this.cars.length)
         {
            this.cars[this.i].x -= this.speeds[this.i];
            if(this.cars[this.i].x < -10)
            {
               this.cars[this.i].x = 555;
               this.cars[this.i].y = 150 + Math.random() * 200;
            }
            if(this.cars[this.i].x > 560)
            {
               this.cars[this.i].x = -5;
               this.cars[this.i].y = 150 + Math.random() * 200;
            }
            ++this.i;
         }
      }
   }
}

